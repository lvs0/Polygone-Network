//! Worker local du plan de contrôle Compute.
//!
//! Les routes `/api/v1/jobs` savaient enregistrer une soumission, un bail et
//! une transition, mais aucun processus ne prenait le bail : un job restait
//! `queued` indéfiniment. Ce module est le maillon manquant — il loue une
//! tâche, l'acquitte, la démarre, exécute la famille déterministe
//! (`echo`, `blake3`), enregistre la sortie et son empreinte, puis termine la
//! tâche ou la fait échouer avec un motif nommé.
//!
//! Portée assumée : un seul worker local, une tâche à la fois par job (le
//! modèle `core` n'autorise qu'un bail actif), aucune sélection par capacité
//! et aucun transport d'artefact. Une tâche exécutée ici prouve la boucle,
//! pas encore le placement distribué.

use std::time::Duration;

use polygone_core::job::JobState;
use polygone_core::task::TaskState;

use crate::jobs::{
    FailRequest, JobStore, JobStoreError, LeaseRequest, TaskOutput, TaskRequest, WorkerRequest,
};

/// Nombre de jobs examinés par passe : le magasin est déjà borné par
/// `MAX_JOBS`, et un worker ne doit pas balayer un état qu'il n'a pas lu.
const JOBS_PER_PASS: usize = crate::jobs::MAX_JOBS;

/// Bail court : une tâche déterministe s'exécute en microsecondes, et un bail
/// trop long garderait un job bloqué après un arrêt brutal.
const LEASE_TTL_SECS: u64 = 60;

/// Worker local : une identité, un magasin, aucune autorité de plus.
#[derive(Clone)]
pub struct LocalWorker {
    store: JobStore,
    identity: String,
}

impl LocalWorker {
    pub fn new(store: JobStore, identity: impl Into<String>) -> Self {
        Self {
            store,
            identity: identity.into(),
        }
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }

    /// Une passe : balaie les échéances, puis avance chaque job d'une tâche au
    /// plus. Rend le nombre de tâches réellement exécutées et terminées.
    pub async fn step(&self) -> usize {
        let now = crate::now_secs();
        self.store.sweep(now).await;
        let jobs = self.store.list_jobs(JOBS_PER_PASS, 0).await;
        let mut executed = 0;
        for job in jobs {
            match self.advance(&job).await {
                Ok(true) => executed += 1,
                Ok(false) => {}
                Err(error) => log::warn!(
                    "worker local : job {} non avancé : {error}",
                    job.spec.id.as_str()
                ),
            }
        }
        executed
    }

    /// Boucle de service : `step` à intervalle régulier, sans état simulé.
    pub async fn run(self, interval: Duration) {
        let mut tick = tokio::time::interval(interval);
        loop {
            tick.tick().await;
            self.step().await;
        }
    }

    /// Prend une tâche publiée d'un job en file et la mène jusqu'au résultat.
    async fn advance(&self, job: &polygone_core::job::JobRecord) -> Result<bool, JobStoreError> {
        if job.state.is_terminal() || job.state != JobState::Queued {
            return Ok(false);
        }
        let Some(task_id) = job
            .task_states
            .iter()
            .find(|(_, state)| **state == TaskState::Published)
            .map(|(id, _)| id.clone())
        else {
            return Ok(false);
        };
        let Some(task) = job
            .spec
            .tasks
            .iter()
            .find(|task| task.id.as_str() == task_id)
        else {
            return Err(JobStoreError::Invalid(format!(
                "tâche {task_id} absente de la spec"
            )));
        };
        let kind = task.kind;
        let input = task.input.clone();
        let max_output_bytes = task.constraints.permissions.max_output_bytes;
        let job_id = job.spec.id.as_str().to_string();

        self.store
            .lease(
                &job_id,
                LeaseRequest {
                    worker: self.identity.clone(),
                    task_id: task_id.clone(),
                    ttl_seconds: LEASE_TTL_SECS,
                },
                crate::now_secs(),
            )
            .await?;
        self.store
            .acknowledge(
                &job_id,
                WorkerRequest {
                    worker: self.identity.clone(),
                },
                crate::now_secs(),
            )
            .await?;
        self.store.start_job(&job_id, crate::now_secs()).await?;

        match kind.execute(&input, max_output_bytes) {
            Ok(output) => {
                let produced_at = crate::now_secs();
                let record = TaskOutput {
                    task_id: task_id.clone(),
                    kind: kind.as_str().to_string(),
                    output_hex: hex::encode(&output),
                    output_len: output.len() as u64,
                    blake3: blake3::hash(&output).to_hex().to_string(),
                    produced_at,
                };
                self.store.record_output(&job_id, record).await?;
                self.store
                    .complete_task(
                        &job_id,
                        TaskRequest {
                            task_id: task_id.clone(),
                        },
                        crate::now_secs(),
                    )
                    .await?;
            }
            Err(error) => {
                self.store
                    .fail_task(
                        &job_id,
                        FailRequest {
                            task_id: task_id.clone(),
                            reason: error.to_string(),
                        },
                        crate::now_secs(),
                    )
                    .await?;
            }
        }
        Ok(true)
    }
}
