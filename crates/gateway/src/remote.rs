//! Worker distant : exécute des tâches sur un **autre** hôte.
//!
//! Le worker local (`worker.rs`) tourne dans le processus de la gateway : il
//! prouve la boucle, pas le placement. Ce module est le worker qui vit sur la
//! machine participante : il interroge la gateway, prend le bail, exécute la
//! tâche **avec ses propres ressources**, puis renvoie la sortie et son
//! empreinte. La gateway recalcule cette empreinte avant d'accepter le succès
//! (`JobStore::complete_task`), donc un worker ne peut pas déclarer un résultat
//! faux sans être refusé.
//!
//! Portée assumée : une tâche à la fois, familles déterministes `echo`/`blake3`,
//! transport HTTP avec jeton porteur. Ce module ne prétend ni à l'isolation
//! d'un code arbitraire, ni à la sélection par capacité.

use std::time::Duration;

use anyhow::{Context, Result, bail};

use crate::http_client::HttpClient;

/// Jobs examinés par passe. Le magasin est déjà borné par `MAX_JOBS`.
const JOBS_PER_PASS: usize = 64;
/// Bail court : une tâche déterministe s'exécute en microsecondes.
const LEASE_TTL_SECS: u64 = 60;

/// Worker d'un pool privé, identifié par le nom que son opérateur a choisi.
pub struct RemoteWorker {
    client: HttpClient,
    identity: String,
}

impl RemoteWorker {
    pub fn new(base_url: &str, token: Option<String>, identity: impl Into<String>) -> Result<Self> {
        let identity = identity.into();
        if identity.trim().is_empty() {
            bail!("le worker doit avoir un nom non vide");
        }
        Ok(Self {
            client: HttpClient::new(base_url, token)?,
            identity,
        })
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }

    pub fn gateway(&self) -> &str {
        self.client.authority()
    }

    /// Une passe : avance au plus une tâche par job en file. Rend le nombre de
    /// tâches réellement exécutées et rapportées.
    pub async fn step(&self) -> Result<usize> {
        let listing = self
            .client
            .get(&format!("/api/v1/jobs?limit={JOBS_PER_PASS}"))
            .await
            .context("liste des jobs illisible")?;
        let jobs = listing
            .get("jobs")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut executed = 0;
        for job in jobs {
            if job.get("state").and_then(serde_json::Value::as_str) != Some("queued") {
                continue;
            }
            match self.advance(&job).await {
                Ok(true) => executed += 1,
                Ok(false) => {}
                Err(error) => log::warn!("worker « {} » : {error}", self.identity),
            }
        }
        Ok(executed)
    }

    /// Boucle de service : une passe par intervalle, sans état simulé.
    pub async fn run(self, interval: Duration) {
        let mut tick = tokio::time::interval(interval);
        loop {
            tick.tick().await;
            if let Err(error) = self.step().await {
                log::warn!(
                    "worker « {} » : gateway {} injoignable ou en refus : {error}",
                    self.identity,
                    self.gateway()
                );
            }
        }
    }

    async fn advance(&self, job: &serde_json::Value) -> Result<bool> {
        let job_id = job
            .get("spec")
            .and_then(|spec| spec.get("id"))
            .and_then(serde_json::Value::as_str)
            .context("job sans identifiant")?
            .to_string();

        let Some(task_id) = published_task(job) else {
            return Ok(false);
        };
        let task = job
            .get("spec")
            .and_then(|spec| spec.get("tasks"))
            .and_then(serde_json::Value::as_array)
            .and_then(|tasks| {
                tasks.iter().find(|task| {
                    task.get("id").and_then(serde_json::Value::as_str) == Some(task_id.as_str())
                })
            })
            .cloned()
            .with_context(|| format!("tâche {task_id} absente de la spec"))?;

        let kind_name = task
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .context("tâche sans famille")?;
        let kind = polygone_core::task::TaskKind::parse(kind_name)
            .with_context(|| format!("famille de tâche inconnue : {kind_name}"))?;
        let input_hex = task
            .get("input")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let input = hex::decode(input_hex).context("entrée de tâche non hexadécimale")?;
        let max_output_bytes = task
            .get("constraints")
            .and_then(|constraints| constraints.get("permissions"))
            .and_then(|permissions| permissions.get("max_output_bytes"))
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        if max_output_bytes == 0 {
            bail!("tâche {task_id} sans contrat de sortie : refus d'exécuter");
        }

        // Bail → acquittement → démarrage : le worker ne calcule rien avant
        // que la gateway lui ait explicitement cédé cette tâche.
        self.client
            .post(
                &format!("/api/v1/jobs/{job_id}/lease"),
                &serde_json::json!({
                    "worker": self.identity,
                    "task_id": task_id,
                    "ttl_seconds": LEASE_TTL_SECS,
                }),
            )
            .await
            .with_context(|| format!("bail refusé pour {task_id}"))?;
        self.client
            .post(
                &format!("/api/v1/jobs/{job_id}/ack"),
                &serde_json::json!({ "worker": self.identity }),
            )
            .await
            .with_context(|| format!("acquittement refusé pour {task_id}"))?;
        self.client
            .post(
                &format!("/api/v1/jobs/{job_id}/start"),
                &serde_json::json!({}),
            )
            .await
            .with_context(|| format!("démarrage refusé pour {task_id}"))?;

        match kind.execute(&input, max_output_bytes) {
            Ok(output) => {
                self.client
                    .post(
                        &format!("/api/v1/jobs/{job_id}/complete"),
                        &serde_json::json!({
                            "task_id": task_id,
                            "worker": self.identity,
                            "output_hex": hex::encode(&output),
                            "blake3": blake3::hash(&output).to_hex().to_string(),
                            "output_len": output.len() as u64,
                        }),
                    )
                    .await
                    .with_context(|| format!("résultat refusé pour {task_id}"))?;
            }
            Err(error) => {
                // Un échec d'exécution est rapporté avec son motif : la tâche
                // ne doit jamais rester `running` parce que le client se tait.
                self.client
                    .post(
                        &format!("/api/v1/jobs/{job_id}/fail"),
                        &serde_json::json!({
                            "task_id": task_id,
                            "worker": self.identity,
                            "reason": error.to_string(),
                        }),
                    )
                    .await
                    .with_context(|| format!("échec non rapporté pour {task_id}"))?;
            }
        }
        Ok(true)
    }
}

/// Première tâche encore `published` d'un job, dans l'ordre stable des clés.
fn published_task(job: &serde_json::Value) -> Option<String> {
    let states = job.get("task_states")?.as_object()?;
    let mut published: Vec<&String> = states
        .iter()
        .filter(|(_, state)| state.as_str() == Some("published"))
        .map(|(id, _)| id)
        .collect();
    published.sort();
    published.first().map(|id| (*id).clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_task_is_picked_in_a_stable_order() {
        let job = serde_json::json!({
            "task_states": { "task_b": "published", "task_a": "published", "task_c": "succeeded" }
        });
        assert_eq!(published_task(&job).as_deref(), Some("task_a"));
    }

    #[test]
    fn a_job_without_published_task_yields_nothing() {
        let job = serde_json::json!({ "task_states": { "task_a": "succeeded" } });
        assert_eq!(published_task(&job), None);
    }

    #[test]
    fn a_nameless_worker_is_refused() {
        assert!(RemoteWorker::new("http://127.0.0.1:1", None, "  ").is_err());
    }
}
