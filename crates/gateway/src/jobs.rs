//! Magasin de pools et de jobs de la gateway : création, bail, cycle de vie,
//! persistance.
//!
//! C'est le **plan de contrôle** du produit Compute : un pool privé, un job
//! batch composé de tâches indépendantes, un bail de tâche à la fois, une
//! machine à états durable. L'exécution réelle reste hors de ce module : un
//! worker acquitte, démarre et termine ; la gateway ne fabrique jamais un
//! résultat.
//!
//! Persistance : un instantané JSON atomique (`0600`) contenant pools et jobs.
//! Un fichier illisible est mis en quarantaine, jamais supprimé, et la
//! gateway repart d'un état vide en le disant dans le log. Sans fichier
//! configuré, l'état est en mémoire seulement — les tests n'écrivent jamais
//! `$HOME` par accident.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use polygone_core::job::{
    JobError, JobId, JobRecord, JobSpec, LeaseTerms, OutputContract, Pool, PoolId, RetryPolicy,
    TaskLease,
};
use polygone_core::task::{
    MAX_TASK_DEADLINE_HORIZON_SECS, TaskConstraints, TaskId, TaskKind, TaskPermissions,
    TaskRequirements, TaskSpec,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

/// Nombre maximal de pools.
pub const MAX_POOLS: usize = 256;
/// Nombre maximal de jobs conservés.
pub const MAX_JOBS: usize = 4096;
/// Durée de bail par défaut : une minute.
pub const DEFAULT_LEASE_TTL_SECS: u64 = 60;
/// Durée de bail maximale acceptée par la gateway.
pub const MAX_LEASE_TTL_SECS: u64 = 15 * 60;

fn one() -> usize {
    1
}

fn default_cpu_cores() -> u32 {
    1
}

fn default_ram_bytes() -> u64 {
    64 * 1024 * 1024
}

fn default_deadline_seconds() -> u64 {
    600
}

fn default_max_attempts() -> u32 {
    1
}

fn default_output_paths() -> Vec<String> {
    vec!["out/result.txt".to_string()]
}

fn default_max_output_bytes() -> u64 {
    64 * 1024
}

/// Corps de `POST /api/v1/pools`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatePoolRequest {
    pub name: String,
    pub owner: String,
}

/// Corps de `POST /api/v1/pools/{id}/members`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddMemberRequest {
    pub node_id: String,
}

/// Corps de `POST /api/v1/jobs`.
///
/// Le client décrit un lot : la gateway génère les identifiants de tâches et
/// construit des [`TaskSpec`] complets. Un client ne peut donc pas fournir un
/// `id`, un `state` ou un résultat que le serveur prendrait pour argent
/// comptant.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateJobRequest {
    pub pool_id: String,
    pub owner: String,
    pub name: String,
    /// Digest BLAKE3 de la charge immuable (64 hex). Facultatif : quand il est
    /// absent, la gateway le dérive des octets d'entrée, pour qu'un client qui
    /// soumet une famille déterministe n'ait pas à recalculer le digest.
    #[serde(default)]
    pub workload_digest: Option<String>,
    #[serde(default = "one")]
    pub task_count: usize,
    pub kind: String,
    #[serde(default)]
    pub input_hex: String,
    #[serde(default = "default_deadline_seconds")]
    pub deadline_in_seconds: u64,
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,
    #[serde(default = "default_cpu_cores")]
    pub cpu_cores: u32,
    #[serde(default = "default_ram_bytes")]
    pub ram_bytes: u64,
    #[serde(default)]
    pub storage_bytes: u64,
    #[serde(default)]
    pub gpu_vram_bytes: u64,
    #[serde(default = "default_output_paths")]
    pub output_paths: Vec<String>,
    #[serde(default = "default_max_output_bytes")]
    pub max_output_bytes: u64,
    #[serde(default)]
    pub allow_network: bool,
    #[serde(default)]
    pub allow_filesystem_write: bool,
}

impl CreateJobRequest {
    fn into_spec(self, id: JobId, now: u64) -> Result<JobSpec, JobStoreError> {
        let pool_id = PoolId::parse(&self.pool_id)
            .map_err(|error| JobStoreError::Invalid(error.to_string()))?;
        let kind = TaskKind::parse(&self.kind).ok_or_else(|| {
            JobStoreError::Invalid(format!("type de tâche inconnu : {}", self.kind))
        })?;
        let input = hex::decode(&self.input_hex)
            .map_err(|_| JobStoreError::Invalid("input_hex n'est pas de l'hexadécimal".into()))?;
        // Le digest identifie la charge épinglée. Fourni, il est validé par
        // `JobSpec::validate` ; absent, il est dérivé des octets réellement
        // soumis — jamais d'un nom de job mutable.
        let workload_digest = self
            .workload_digest
            .unwrap_or_else(|| blake3::hash(&input).to_hex().to_string());
        if self.task_count == 0 || self.task_count > polygone_core::job::MAX_JOB_TASKS {
            return Err(JobStoreError::Invalid("task_count hors bornes".into()));
        }
        if self.deadline_in_seconds == 0
            || self.deadline_in_seconds > MAX_TASK_DEADLINE_HORIZON_SECS
        {
            return Err(JobStoreError::Invalid(
                "deadline_in_seconds hors bornes".into(),
            ));
        }

        let mut tasks = Vec::with_capacity(self.task_count);
        for _ in 0..self.task_count {
            let task_id = TaskId::parse(format!("task_{}", crate::uuid_short()))
                .map_err(|error| JobStoreError::Invalid(error.to_string()))?;
            tasks.push(TaskSpec {
                id: task_id,
                owner: self.owner.clone(),
                kind,
                input: input.clone(),
                requirements: TaskRequirements {
                    cpu_cores: self.cpu_cores,
                    ram_bytes: self.ram_bytes,
                    storage_bytes: self.storage_bytes,
                    gpu_vram_bytes: self.gpu_vram_bytes,
                },
                constraints: TaskConstraints {
                    deadline_unix: now.saturating_add(self.deadline_in_seconds),
                    max_attempts: self.max_attempts,
                    permissions: TaskPermissions {
                        allow_network: self.allow_network,
                        allow_filesystem_write: self.allow_filesystem_write,
                        max_output_bytes: self.max_output_bytes,
                    },
                },
            });
        }

        Ok(JobSpec {
            id,
            pool_id,
            owner: self.owner,
            name: self.name,
            workload_digest,
            tasks,
            retry: RetryPolicy {
                max_attempts: self.max_attempts,
                base_delay_ms: 1_000,
                max_delay_ms: 60_000,
            },
            output_contract: OutputContract {
                expected_paths: self.output_paths,
                max_output_bytes: self.max_output_bytes,
            },
        })
    }
}

/// Corps de `POST /api/v1/jobs/{id}/lease`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeaseRequest {
    pub worker: String,
    pub task_id: String,
    #[serde(default)]
    pub ttl_seconds: u64,
}

/// Corps de `POST /api/v1/jobs/{id}/ack`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerRequest {
    pub worker: String,
}

/// Corps de `POST /api/v1/jobs/{id}/complete`.
///
/// Un worker distant joint sa sortie au même appel que la transition : la
/// gateway ne peut donc pas enregistrer un succès sans les octets qui le
/// justifient. `worker` doit être celui du bail actif : un client qui ne détient
/// pas le bail ne peut pas terminer la tâche. `blake3` et `output_len` sont
/// **annoncés** par le worker et ne sont jamais crus sur parole : l'empreinte
/// est recalculée sur les octets reçus, et tout écart est refusé avant la
/// transition. Ce contrôle ne remplace pas une signature du résultat : le jeton
/// d'API reste la frontière d'autorité du plan de contrôle.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRequest {
    pub task_id: String,
    pub worker: String,
    #[serde(default)]
    pub output_hex: Option<String>,
    #[serde(default)]
    pub blake3: Option<String>,
    #[serde(default)]
    pub output_len: Option<u64>,
}

impl TaskRequest {
    /// Transition sans sortie : le worker n'a aucun octet à transmettre.
    pub fn for_task(task_id: impl Into<String>, worker: impl Into<String>) -> Self {
        Self {
            task_id: task_id.into(),
            worker: worker.into(),
            output_hex: None,
            blake3: None,
            output_len: None,
        }
    }
}

/// Corps de `POST /api/v1/jobs/{id}/fail`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FailRequest {
    pub task_id: String,
    pub worker: String,
    pub reason: String,
}

/// Erreurs du magasin, traduites en codes HTTP par le routeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobStoreError {
    Invalid(String),
    NotFound(String),
    Conflict(String),
    /// Sortie refusée : empreinte recalculée différente, longueur incohérente
    /// ou octets au-delà du contrat. Rien n'est enregistré dans ce cas.
    Integrity(String),
    Full,
    Persistence(String),
}

impl std::fmt::Display for JobStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(message) => write!(formatter, "{message}"),
            Self::NotFound(what) => write!(formatter, "{what} inconnu"),
            Self::Conflict(message) => write!(formatter, "{message}"),
            Self::Integrity(message) => write!(formatter, "intégrité refusée : {message}"),
            Self::Full => formatter.write_str("limite atteinte"),
            Self::Persistence(message) => write!(formatter, "persistance impossible : {message}"),
        }
    }
}

impl From<JobError> for JobStoreError {
    fn from(error: JobError) -> Self {
        match error {
            JobError::UnknownTask(_)
            | JobError::IllegalTransition { .. }
            | JobError::TerminalState(_)
            | JobError::LeaseNotForThisJob
            | JobError::LeaseExpired
            | JobError::LeaseWorkerMismatch { .. }
            | JobError::NoActiveLease
            | JobError::DeadlineNotReached
            | JobError::AttemptsExhausted { .. } => Self::Conflict(error.to_string()),
            JobError::EmptyFailureReason => Self::Invalid(error.to_string()),
            other => Self::Invalid(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Snapshot {
    #[serde(default)]
    pools: HashMap<String, Pool>,
    #[serde(default)]
    jobs: HashMap<String, JobRecord>,
    #[serde(default)]
    outputs: HashMap<String, HashMap<String, TaskOutput>>,
}

struct Inner {
    pools: HashMap<String, Pool>,
    jobs: HashMap<String, JobRecord>,
    outputs: HashMap<String, HashMap<String, TaskOutput>>,
    file: Option<PathBuf>,
}

/// Sortie d'une tâche exécutée localement : bornée par le contrat, empreintée
/// et relue par l'API. Un résultat absent n'est jamais affiché comme vide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskOutput {
    pub task_id: String,
    pub kind: String,
    pub output_hex: String,
    pub output_len: u64,
    pub blake3: String,
    pub produced_at: u64,
}

/// Magasin partageable (les clones partagent le même état).
#[derive(Clone)]
pub struct JobStore {
    inner: Arc<Mutex<Inner>>,
    events: Option<crate::events::EventBus>,
}

impl JobStore {
    /// Ouvre le magasin et recharge l'instantané s'il existe.
    pub fn new(file: Option<PathBuf>) -> Self {
        let snapshot = match file.as_deref() {
            Some(path) => load(path),
            None => Snapshot::default(),
        };
        Self {
            inner: Arc::new(Mutex::new(Inner {
                pools: snapshot.pools,
                jobs: snapshot.jobs,
                outputs: snapshot.outputs,
                file,
            })),
            events: None,
        }
    }

    pub fn with_events(mut self, events: crate::events::EventBus) -> Self {
        self.events = Some(events);
        self
    }

    fn emit(&self, kind: &str, data: serde_json::Value) {
        if let Some(bus) = &self.events {
            bus.emit(kind, data);
        }
    }

    pub async fn persisted(&self) -> bool {
        self.inner.lock().await.file.is_some()
    }

    /// Crée un pool privé. L'identifiant est généré côté serveur ; le
    /// propriétaire est conservé tel que validé par `Pool::new`.
    pub async fn create_pool(
        &self,
        request: CreatePoolRequest,
        now: u64,
    ) -> Result<Pool, JobStoreError> {
        let mut inner = self.inner.lock().await;
        if inner.pools.len() >= MAX_POOLS {
            return Err(JobStoreError::Full);
        }
        let id = loop {
            let candidate = PoolId::parse(format!("pool_{}", crate::uuid_short()))
                .map_err(|error| JobStoreError::Invalid(error.to_string()))?;
            if !inner.pools.contains_key(candidate.as_str()) {
                break candidate;
            }
        };
        let pool = Pool::new(id, request.name, request.owner, now)?;
        let id = pool.id.as_str().to_string();
        let previous = inner.pools.insert(id.clone(), pool.clone());
        if let Err(error) = persist_inner(&inner) {
            match previous {
                Some(pool) => {
                    inner.pools.insert(id, pool);
                }
                None => {
                    inner.pools.remove(&id);
                }
            }
            return Err(JobStoreError::Persistence(error));
        }
        self.emit("pool_created", serde_json::json!({ "id": id }));
        Ok(pool)
    }

    pub async fn list_pools(&self) -> Vec<Pool> {
        let mut pools: Vec<Pool> = self.inner.lock().await.pools.values().cloned().collect();
        pools.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| left.id.as_str().cmp(right.id.as_str()))
        });
        pools
    }

    pub async fn get_pool(&self, id: &str) -> Result<Pool, JobStoreError> {
        self.inner
            .lock()
            .await
            .pools
            .get(id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("pool".into()))
    }

    /// Ajoute un membre au pool. Idempotent : un `node_id` déjà présent n'est
    /// pas dupliqué et l'opération réussit.
    pub async fn add_member(
        &self,
        pool_id: &str,
        request: AddMemberRequest,
    ) -> Result<Pool, JobStoreError> {
        let mut inner = self.inner.lock().await;
        let mut pool = inner
            .pools
            .get(pool_id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("pool".into()))?;
        pool.add_member(&request.node_id)?;
        inner.pools.insert(pool_id.to_string(), pool.clone());
        if let Err(error) = persist_inner(&inner) {
            return Err(JobStoreError::Persistence(error));
        }
        self.emit(
            "pool_member_added",
            serde_json::json!({ "pool_id": pool_id, "node_id": request.node_id }),
        );
        Ok(pool)
    }

    /// Crée un job validé et mis en file. Le pool doit exister : un job ne
    /// désigne jamais un pool fantôme.
    pub async fn create_job(
        &self,
        request: CreateJobRequest,
        now: u64,
    ) -> Result<JobRecord, JobStoreError> {
        let mut inner = self.inner.lock().await;
        if inner.jobs.len() >= MAX_JOBS {
            return Err(JobStoreError::Full);
        }
        let pool_id = request.pool_id.clone();
        if !inner.pools.contains_key(&pool_id) {
            return Err(JobStoreError::NotFound("pool".into()));
        }
        let id = loop {
            let candidate = JobId::parse(format!("job_{}", crate::uuid_short()))
                .map_err(|error| JobStoreError::Invalid(error.to_string()))?;
            if !inner.jobs.contains_key(candidate.as_str()) {
                break candidate;
            }
        };
        let spec = request.into_spec(id, now)?;
        let mut job = JobRecord::new(spec, now)?;
        job.validate(now)?;
        job.queue(now)?;

        let id = job.spec.id.as_str().to_string();
        inner.jobs.insert(id.clone(), job.clone());
        if let Err(error) = persist_inner(&inner) {
            inner.jobs.remove(&id);
            return Err(JobStoreError::Persistence(error));
        }
        self.emit(
            "job_created",
            serde_json::json!({
                "id": id,
                "pool_id": pool_id,
                "tasks": job.task_states.len(),
                "state": job.state.as_str(),
            }),
        );
        Ok(job)
    }

    /// Lit un job et fait avancer ses baux/retries/échéances avant de répondre.
    pub async fn get_job(&self, id: &str, now: u64) -> Result<JobRecord, JobStoreError> {
        let mut inner = self.inner.lock().await;
        let changed = sweep_job(&mut inner, id, now)?;
        let job = inner
            .jobs
            .get(id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("job".into()))?;
        if changed && let Err(error) = persist_inner(&inner) {
            log::error!("gateway : persistance des jobs impossible : {error}");
        }
        Ok(job)
    }

    pub async fn list_jobs(&self, limit: usize, offset: usize) -> Vec<JobRecord> {
        let mut jobs: Vec<JobRecord> = self.inner.lock().await.jobs.values().cloned().collect();
        jobs.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| left.spec.id.as_str().cmp(right.spec.id.as_str()))
        });
        jobs.into_iter().skip(offset).take(limit).collect()
    }

    /// Enregistre la sortie d'une tâche et son empreinte. Le résultat est
    /// persisté avec le même instantané atomique que le job : un job
    /// `succeeded` sans sortie relue serait une promesse creuse.
    pub async fn record_output(
        &self,
        job_id: &str,
        output: TaskOutput,
    ) -> Result<(), JobStoreError> {
        let mut inner = self.inner.lock().await;
        if !inner.jobs.contains_key(job_id) {
            return Err(JobStoreError::NotFound("job".into()));
        }
        inner
            .outputs
            .entry(job_id.to_string())
            .or_default()
            .insert(output.task_id.clone(), output.clone());
        if let Err(error) = persist_inner(&inner) {
            if let Some(outputs) = inner.outputs.get_mut(job_id) {
                outputs.remove(&output.task_id);
            }
            return Err(JobStoreError::Persistence(error));
        }
        self.emit(
            "job_task_output",
            serde_json::json!({
                "id": job_id,
                "task_id": output.task_id,
                "blake3": output.blake3,
                "output_len": output.output_len,
            }),
        );
        Ok(())
    }

    /// Sorties connues d'un job, triées par identifiant de tâche pour que deux
    /// lectures rendent le même ordre.
    pub async fn outputs(&self, job_id: &str) -> Result<Vec<TaskOutput>, JobStoreError> {
        let inner = self.inner.lock().await;
        if !inner.jobs.contains_key(job_id) {
            return Err(JobStoreError::NotFound("job".into()));
        }
        let mut outputs: Vec<TaskOutput> = inner
            .outputs
            .get(job_id)
            .map(|outputs| outputs.values().cloned().collect())
            .unwrap_or_default();
        outputs.sort_by(|left, right| left.task_id.cmp(&right.task_id));
        Ok(outputs)
    }

    pub async fn cancel_job(&self, id: &str, now: u64) -> Result<JobRecord, JobStoreError> {
        let mut inner = self.inner.lock().await;
        let mut job = inner
            .jobs
            .get(id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("job".into()))?;
        job.cancel(now)?;
        inner.jobs.insert(id.to_string(), job.clone());
        if let Err(error) = persist_inner(&inner) {
            return Err(JobStoreError::Persistence(error));
        }
        self.emit(
            "job_cancelled",
            serde_json::json!({ "id": id, "state": job.state.as_str() }),
        );
        Ok(job)
    }

    /// Loue une tâche du job à un worker. Un seul bail actif par job, comme le
    /// modèle `core` : c'est le premier ordonnanceur volontairement simple.
    pub async fn lease(
        &self,
        job_id: &str,
        request: LeaseRequest,
        now: u64,
    ) -> Result<JobRecord, JobStoreError> {
        let mut inner = self.inner.lock().await;
        let mut job = inner
            .jobs
            .get(job_id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("job".into()))?;
        let task = TaskId::parse(&request.task_id)
            .map_err(|error| JobStoreError::Invalid(error.to_string()))?;
        let attempt = job.attempts_for_task(task.as_str()) + 1;
        let ttl = match request.ttl_seconds {
            0 => DEFAULT_LEASE_TTL_SECS,
            value => value.clamp(1, MAX_LEASE_TTL_SECS),
        };
        let lease = TaskLease::new(
            format!("lease_{}", crate::uuid_short()),
            job.spec.id.clone(),
            job.spec.pool_id.clone(),
            task,
            request.worker,
            LeaseTerms {
                attempt,
                issued_at: now,
                ttl_secs: ttl,
            },
        )?;
        job.lease(lease, now)?;
        inner.jobs.insert(job_id.to_string(), job.clone());
        if let Err(error) = persist_inner(&inner) {
            return Err(JobStoreError::Persistence(error));
        }
        self.emit(
            "job_leased",
            serde_json::json!({
                "id": job_id,
                "worker": job.active_lease.as_ref().map(|lease| lease.worker.clone()),
                "attempt": attempt,
                "expires_at": job.active_lease.as_ref().map(|lease| lease.expires_at),
            }),
        );
        Ok(job)
    }

    pub async fn acknowledge(
        &self,
        job_id: &str,
        request: WorkerRequest,
        now: u64,
    ) -> Result<JobRecord, JobStoreError> {
        self.transition(job_id, now, |job| job.acknowledge(&request.worker, now))
            .await
    }

    pub async fn start_job(&self, job_id: &str, now: u64) -> Result<JobRecord, JobStoreError> {
        self.transition(job_id, now, |job| job.start(now)).await
    }

    /// Vérifie que l'appelant est le worker du bail actif pour cette tâche.
    ///
    /// Ce contrôle lie la transition au locataire désigné par la gateway. Il ne
    /// remplace pas une signature ML-DSA du résultat : le jeton d'API reste la
    /// frontière d'autorité du plan de contrôle.
    fn ensure_leased_worker(
        job: &polygone_core::job::JobRecord,
        worker: &str,
        task_id: &str,
        now: u64,
    ) -> Result<(), JobError> {
        let lease = job.active_lease.as_ref().ok_or(JobError::NoActiveLease)?;
        if lease.worker != worker {
            return Err(JobError::LeaseWorkerMismatch {
                expected: lease.worker.clone(),
                got: worker.to_string(),
            });
        }
        if lease.task_id.as_str() != task_id {
            return Err(JobError::UnknownTask(task_id.to_string()));
        }
        if lease.is_expired(now) {
            return Err(JobError::LeaseExpired);
        }
        Ok(())
    }

    /// Termine une tâche, avec ou sans sortie.
    ///
    /// Une sortie joignable à l'appel est vérifiée **puis** enregistrée dans la
    /// même opération que la transition : un job `succeeded` a donc toujours
    /// des octets dont l'empreinte a été recalculée ici, pas sur la parole du
    /// worker. Le worker doit en plus être le locataire du bail actif.
    pub async fn complete_task(
        &self,
        job_id: &str,
        request: TaskRequest,
        now: u64,
    ) -> Result<JobRecord, JobStoreError> {
        let mut inner = self.inner.lock().await;
        let mut job = inner
            .jobs
            .get(job_id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("job".into()))?;
        Self::ensure_leased_worker(&job, &request.worker, &request.task_id, now)
            .map_err(JobStoreError::from)?;
        let output = Self::verify_task_output(&job, &request, now)?;
        job.complete_task(&request.task_id, now)?;
        inner.jobs.insert(job_id.to_string(), job.clone());
        if let Some(output) = &output {
            inner
                .outputs
                .entry(job_id.to_string())
                .or_default()
                .insert(output.task_id.clone(), output.clone());
        }
        if let Err(error) = persist_inner(&inner) {
            return Err(JobStoreError::Persistence(error));
        }
        self.emit(
            "job_task_succeeded",
            serde_json::json!({
                "id": job_id,
                "task_id": request.task_id,
                "state": job.state.as_str(),
            }),
        );
        if let Some(output) = output {
            self.emit(
                "job_task_output",
                serde_json::json!({
                    "id": job_id,
                    "task_id": output.task_id,
                    "blake3": output.blake3,
                    "output_len": output.output_len,
                }),
            );
        }
        Ok(job)
    }

    pub async fn fail_task(
        &self,
        job_id: &str,
        request: FailRequest,
        now: u64,
    ) -> Result<JobRecord, JobStoreError> {
        let job = self
            .transition(job_id, now, |job| {
                Self::ensure_leased_worker(job, &request.worker, &request.task_id, now)?;
                job.fail_task(&request.task_id, &request.reason, now)
            })
            .await?;
        self.emit(
            "job_task_failed",
            serde_json::json!({
                "id": job_id,
                "task_id": request.task_id,
                "state": job.state.as_str(),
            }),
        );
        Ok(job)
    }

    /// Vérifie la sortie annoncée par un worker, ou refuse.
    ///
    /// Trois refus nommés, tous fail-closed : une empreinte sans octets, des
    /// octets au-delà du contrat de sortie de la tâche, et un écart entre
    /// l'empreinte annoncée et celle recalculée sur le fil.
    fn verify_task_output(
        job: &polygone_core::job::JobRecord,
        request: &TaskRequest,
        now: u64,
    ) -> Result<Option<TaskOutput>, JobStoreError> {
        let Some(hex_output) = request.output_hex.as_deref() else {
            if request.blake3.is_some() || request.output_len.is_some() {
                return Err(JobStoreError::Integrity(
                    "empreinte ou longueur annoncée sans octets de sortie".into(),
                ));
            }
            return Ok(None);
        };
        let task = job
            .spec
            .tasks
            .iter()
            .find(|task| task.id.as_str() == request.task_id)
            .ok_or_else(|| {
                JobStoreError::Invalid(format!("tâche {} absente de la spec", request.task_id))
            })?;
        let bytes = hex::decode(hex_output).map_err(|_| {
            JobStoreError::Integrity("output_hex n'est pas de l'hexadécimal".into())
        })?;
        let max = task.constraints.permissions.max_output_bytes;
        if bytes.len() as u64 > max {
            return Err(JobStoreError::Integrity(format!(
                "sortie de {} octets au-delà du contrat ({max})",
                bytes.len()
            )));
        }
        let claimed = request.blake3.as_deref().ok_or_else(|| {
            JobStoreError::Integrity("empreinte BLAKE3 absente : rien à vérifier".into())
        })?;
        let computed = blake3::hash(&bytes).to_hex().to_string();
        if !claimed.eq_ignore_ascii_case(&computed) {
            return Err(JobStoreError::Integrity(format!(
                "empreinte annoncée {claimed} ≠ empreinte recalculée {computed}"
            )));
        }
        if let Some(declared) = request.output_len
            && declared != bytes.len() as u64
        {
            return Err(JobStoreError::Integrity(format!(
                "longueur annoncée {declared} ≠ longueur reçue {}",
                bytes.len()
            )));
        }
        Ok(Some(TaskOutput {
            task_id: request.task_id.clone(),
            kind: task.kind.as_str().to_string(),
            output_hex: hex::encode(&bytes),
            output_len: bytes.len() as u64,
            blake3: computed,
            produced_at: now,
        }))
    }

    async fn transition<F>(
        &self,
        job_id: &str,
        _now: u64,
        apply: F,
    ) -> Result<JobRecord, JobStoreError>
    where
        F: FnOnce(&mut JobRecord) -> Result<(), JobError>,
    {
        let mut inner = self.inner.lock().await;
        let mut job = inner
            .jobs
            .get(job_id)
            .cloned()
            .ok_or_else(|| JobStoreError::NotFound("job".into()))?;
        apply(&mut job)?;
        inner.jobs.insert(job_id.to_string(), job.clone());
        if let Err(error) = persist_inner(&inner) {
            return Err(JobStoreError::Persistence(error));
        }
        Ok(job)
    }

    /// Fait avancer tous les jobs : bail expiré → `retry_wait`, délai de retry
    /// écoulé → `queued`, échéance atteinte → `expired`. Rend le nombre de jobs
    /// modifiés. Ne prétend jamais avoir « repris » un job qu'il n'a pas lu.
    pub async fn sweep(&self, now: u64) -> usize {
        let mut inner = self.inner.lock().await;
        let ids: Vec<String> = inner.jobs.keys().cloned().collect();
        let mut changed = 0;
        for id in ids {
            if sweep_job(&mut inner, &id, now).unwrap_or(false) {
                changed += 1;
            }
        }
        if changed > 0
            && let Err(error) = persist_inner(&inner)
        {
            log::error!("gateway : persistance du balayage impossible : {error}");
        }
        changed
    }
}

fn sweep_job(inner: &mut Inner, id: &str, now: u64) -> Result<bool, JobStoreError> {
    let Some(job) = inner.jobs.get_mut(id) else {
        return Ok(false);
    };
    if job.state.is_terminal() {
        return Ok(false);
    }
    let mut changed = false;
    if job.lease_expired(now)? {
        changed = true;
    }
    if job.retry_ready(now)? {
        changed = true;
    }
    if job.is_expired_at(now) && job.expire(now).is_ok() {
        changed = true;
    }
    Ok(changed)
}

fn persist_inner(inner: &Inner) -> Result<(), String> {
    let Some(path) = inner.file.as_deref() else {
        return Ok(());
    };
    let snapshot = Snapshot {
        pools: inner.pools.clone(),
        jobs: inner.jobs.clone(),
        outputs: inner.outputs.clone(),
    };
    persist(path, &snapshot)
}

fn load(path: &Path) -> Snapshot {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Snapshot::default(),
        Err(error) => {
            log::warn!(
                "gateway : lecture de {} impossible ({error}) — pools/jobs vides",
                path.display()
            );
            return Snapshot::default();
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            log::error!(
                "gateway : {} illisible ({error}) — mise en quarantaine",
                path.display()
            );
            let target = path.with_extension(format!("corrupt-{}", crate::now_secs()));
            if let Err(error) = std::fs::rename(path, &target) {
                log::error!("gateway : quarantaine impossible : {error}");
            } else {
                log::warn!("gateway : fichier conservé sous {}", target.display());
            }
            Snapshot::default()
        }
    }
}

/// Écriture atomique : temporaire, `sync_all`, `rename`, fsync du répertoire,
/// permissions `0600`. Un job reconnu n'est jamais un job non durable.
fn persist(path: &Path, snapshot: &Snapshot) -> Result<(), String> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let body = serde_json::to_vec_pretty(snapshot).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");

    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temporary)
        .map_err(|error| error.to_string())?;
    file.write_all(&body).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    drop(file);
    std::fs::rename(&temporary, path).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        && let Ok(directory) = std::fs::File::open(parent)
    {
        let _ = directory.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_800_000_000;

    fn temp_path(label: &str) -> PathBuf {
        let unique = format!(
            "polygone-jobs-{label}-{}-{}",
            std::process::id(),
            crate::uuid_short()
        );
        std::env::temp_dir().join(unique).join("jobs.json")
    }

    fn pool_request() -> CreatePoolRequest {
        CreatePoolRequest {
            name: "lab".to_string(),
            owner: "owner-node".to_string(),
        }
    }

    fn job_request(pool: &str) -> CreateJobRequest {
        CreateJobRequest {
            pool_id: pool.to_string(),
            owner: "owner-node".to_string(),
            name: "sample".to_string(),
            workload_digest: Some("ab".repeat(32)),
            task_count: 2,
            kind: "echo".to_string(),
            input_hex: hex::encode(b"hello"),
            deadline_in_seconds: 600,
            max_attempts: 2,
            cpu_cores: 1,
            ram_bytes: 1024,
            storage_bytes: 0,
            gpu_vram_bytes: 0,
            output_paths: vec!["out/result.txt".to_string()],
            max_output_bytes: 64 * 1024,
            allow_network: false,
            allow_filesystem_write: false,
        }
    }

    #[tokio::test]
    async fn an_absent_workload_digest_is_derived_from_the_input_bytes() {
        let store = JobStore::new(None);
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();
        let mut request = job_request(pool.id.as_str());
        request.workload_digest = None;
        request.input_hex = hex::encode(b"polygone");
        let job = store.create_job(request, NOW).await.unwrap();
        assert_eq!(
            job.spec.workload_digest,
            blake3::hash(b"polygone").to_hex().to_string()
        );
    }

    #[tokio::test]
    async fn a_provided_workload_digest_is_still_validated() {
        let store = JobStore::new(None);
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();
        let mut request = job_request(pool.id.as_str());
        request.workload_digest = Some("not-a-digest".to_string());
        let error = store.create_job(request, NOW).await.unwrap_err();
        assert!(matches!(error, JobStoreError::Invalid(_)), "{error:?}");
        assert!(store.list_jobs(10, 0).await.is_empty());
    }

    #[tokio::test]
    async fn pool_and_job_lifecycle_run_end_to_end() {
        let store = JobStore::new(None);
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();
        store
            .add_member(
                pool.id.as_str(),
                AddMemberRequest {
                    node_id: "node-a".into(),
                },
            )
            .await
            .unwrap();
        let job = store
            .create_job(job_request(pool.id.as_str()), NOW)
            .await
            .unwrap();
        assert_eq!(job.task_states.len(), 2);
        assert_eq!(job.state.as_str(), "queued");
        let first_task = job.task_states.keys().next().unwrap().clone();

        let leased = store
            .lease(
                job.spec.id.as_str(),
                LeaseRequest {
                    worker: "node-a".to_string(),
                    task_id: first_task.clone(),
                    ttl_seconds: 60,
                },
                NOW,
            )
            .await
            .unwrap();
        assert_eq!(leased.state.as_str(), "leased");
        store
            .acknowledge(
                job.spec.id.as_str(),
                WorkerRequest {
                    worker: "node-a".into(),
                },
                NOW + 1,
            )
            .await
            .unwrap();
        store
            .start_job(job.spec.id.as_str(), NOW + 2)
            .await
            .unwrap();
        let done = store
            .complete_task(
                job.spec.id.as_str(),
                TaskRequest::for_task(first_task, "node-a"),
                NOW + 3,
            )
            .await
            .unwrap();
        // Le lot n'est pas terminé : il revient en file, une tâche réussie.
        assert_eq!(done.state.as_str(), "queued");
        assert_eq!(done.tasks_succeeded(), (1, 2));
    }

    #[tokio::test]
    async fn completion_requires_the_leased_worker() {
        let store = JobStore::new(None);
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();
        let job = store
            .create_job(job_request(pool.id.as_str()), NOW)
            .await
            .unwrap();
        let task = job.task_states.keys().next().unwrap().clone();
        store
            .lease(
                job.spec.id.as_str(),
                LeaseRequest {
                    worker: "node-a".into(),
                    task_id: task.clone(),
                    ttl_seconds: 60,
                },
                NOW,
            )
            .await
            .unwrap();
        store
            .acknowledge(
                job.spec.id.as_str(),
                WorkerRequest {
                    worker: "node-a".into(),
                },
                NOW + 1,
            )
            .await
            .unwrap();
        store
            .start_job(job.spec.id.as_str(), NOW + 2)
            .await
            .unwrap();

        let forged = store
            .complete_task(
                job.spec.id.as_str(),
                TaskRequest::for_task(task.clone(), "node-b"),
                NOW + 3,
            )
            .await
            .unwrap_err();
        assert!(
            matches!(forged, JobStoreError::Conflict(_)),
            "un worker sans bail doit être refusé : {forged}"
        );
        let done = store
            .complete_task(
                job.spec.id.as_str(),
                TaskRequest::for_task(task, "node-a"),
                NOW + 3,
            )
            .await
            .unwrap();
        assert_eq!(done.tasks_succeeded(), (1, 2));
    }

    #[tokio::test]
    async fn job_creation_requires_an_existing_pool() {
        let store = JobStore::new(None);
        let error = store
            .create_job(job_request("pool_missing"), NOW)
            .await
            .unwrap_err();
        assert_eq!(error, JobStoreError::NotFound("pool".into()));
    }

    #[tokio::test]
    async fn lease_expiry_is_visible_and_retryable() {
        let store = JobStore::new(None);
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();
        let job = store
            .create_job(job_request(pool.id.as_str()), NOW)
            .await
            .unwrap();
        let task = job.task_states.keys().next().unwrap().clone();
        store
            .lease(
                job.spec.id.as_str(),
                LeaseRequest {
                    worker: "node-a".into(),
                    task_id: task,
                    ttl_seconds: 30,
                },
                NOW,
            )
            .await
            .unwrap();

        let swept = store.sweep(NOW + 31).await;
        assert_eq!(swept, 1);
        let after = store.get_job(job.spec.id.as_str(), NOW + 31).await.unwrap();
        assert_eq!(after.state.as_str(), "retry_wait");
        assert_eq!(
            after.attempts[0].outcome,
            polygone_core::job::AttemptOutcome::LeaseLost
        );
    }

    #[tokio::test]
    async fn state_survives_a_reopen() {
        let path = temp_path("reopen");
        let store = JobStore::new(Some(path.clone()));
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();
        store
            .create_job(job_request(pool.id.as_str()), NOW)
            .await
            .unwrap();
        drop(store);

        let reopened = JobStore::new(Some(path));
        assert!(reopened.persisted().await);
        assert_eq!(reopened.list_pools().await.len(), 1);
        assert_eq!(reopened.list_jobs(50, 0).await.len(), 1);
    }

    #[tokio::test]
    async fn unknown_kind_and_network_permission_are_refused() {
        let store = JobStore::new(None);
        let pool = store.create_pool(pool_request(), NOW).await.unwrap();

        let mut unknown = job_request(pool.id.as_str());
        unknown.kind = "shell".to_string();
        assert!(matches!(
            store.create_job(unknown, NOW).await.unwrap_err(),
            JobStoreError::Invalid(_)
        ));

        let mut network = job_request(pool.id.as_str());
        network.allow_network = true;
        assert!(matches!(
            store.create_job(network, NOW).await.unwrap_err(),
            JobStoreError::Invalid(_)
        ));
    }
}
