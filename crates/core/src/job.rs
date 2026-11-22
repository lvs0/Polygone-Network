//! Pool privé, job batch et bail de tâche — le modèle produit du reset.
//!
//! Ce module ne fait **aucune E/S** et ne connaît ni socket ni disque. Il fixe
//! ce qui est vrai d'un pool, d'un job et d'un bail :
//!
//! - un **pool** a une identité, un nom, un propriétaire et une liste de
//!   membres explicitement ajoutés ; retirer un membre lui retire l'accès aux
//!   nouveaux jobs ;
//! - un **job** est un lot de tâches indépendantes, une charge immuable
//!   identifiée par digest, un contrat de sortie et une politique de retry
//!   bornée ; son état suit le cycle `CREATED → VALIDATING → QUEUED → LEASED →
//!   ACCEPTED → RUNNING → SUCCEEDED`, avec `RETRY_WAIT` et les états terminaux
//!   `FAILED`, `CANCELLED`, `EXPIRED` ;
//! - un **bail de tâche** a un identifiant, une expiration et un worker ; il
//!   doit être acquitté explicitement et son expiration rend la tâche
//!   récupérable.
//!
//! L'historique des tentatives est **séparé** de l'identité logique de la
//! tâche : une nouvelle tentative réutilise la même tâche, avec une nouvelle
//! entrée dans `attempts`. Aucune ligne d'historique ne remplace l'identité.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::task::{TaskError, TaskId, TaskSpec, TaskState};

/// Longueur maximale d'un identifiant de pool ou de job.
pub const MAX_JOB_ID_LEN: usize = 80;
/// Longueur maximale d'un nom de pool ou de job.
pub const MAX_JOB_NAME_LEN: usize = 128;
/// Nombre maximal de tâches dans un job.
pub const MAX_JOB_TASKS: usize = 512;
/// Nombre maximal de chemins de sortie déclarés.
pub const MAX_OUTPUT_PATHS: usize = 64;
/// Longueur maximale d'un chemin de sortie.
pub const MAX_OUTPUT_PATH_LEN: usize = 256;
/// Durée de bail maximale : au-delà, un worker mort garderait une tâche trop
/// longtemps.
pub const MAX_LEASE_TTL_SECS: u64 = 60 * 60;
/// Nombre de tentatives maximal par tâche.
pub const MAX_JOB_ATTEMPTS: u32 = 8;
/// Délai de base maximal d'un retry (1 minute).
pub const MAX_RETRY_BASE_MS: u64 = 60_000;
/// Délai de retry plafond (10 minutes).
pub const MAX_RETRY_DELAY_MS: u64 = 10 * 60_000;

/// Erreurs du modèle pool/job/bail.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum JobError {
    #[error("identifiant de {kind} invalide : {value}")]
    InvalidId { kind: &'static str, value: String },
    #[error("champ vide : {0}")]
    EmptyField(&'static str),
    #[error("champ trop long : {0}")]
    FieldTooLong(&'static str),
    #[error("caractère de contrôle dans : {0}")]
    ControlCharacter(&'static str),
    #[error("digest de charge invalide : 64 caractères hexadécimaux attendus")]
    InvalidWorkloadDigest,
    #[error("un job doit contenir au moins une tâche")]
    NoTasks,
    #[error("trop de tâches dans un job ({count}, maximum {MAX_JOB_TASKS})")]
    TooManyTasks { count: usize },
    #[error("identifiant de tâche présent plusieurs fois : {0}")]
    DuplicateTask(TaskId),
    #[error("politique de retry incohérente pour la tâche {task} : {task_attempts} côté tâche, {job_attempts} côté job")]
    RetryPolicyMismatch {
        task: TaskId,
        task_attempts: u32,
        job_attempts: u32,
    },
    #[error("politique de retry invalide : {0}")]
    InvalidRetryPolicy(&'static str),
    #[error("contrat de sortie invalide : {0}")]
    InvalidOutputContract(&'static str),
    #[error("tâche invalide {task} : {source}")]
    InvalidTask {
        task: TaskId,
        #[source]
        source: TaskError,
    },
    #[error("transition de job interdite : {from} → {to}")]
    IllegalTransition { from: JobState, to: JobState },
    #[error("état terminal : {0}")]
    TerminalState(JobState),
    #[error("tâche inconnue dans ce job : {0}")]
    UnknownTask(String),
    #[error("bail d'un autre job")]
    LeaseNotForThisJob,
    #[error("bail expiré")]
    LeaseExpired,
    #[error("worker du bail ({expected}) différent de l'appelant ({got})")]
    LeaseWorkerMismatch { expected: String, got: String },
    #[error("aucun bail actif")]
    NoActiveLease,
    #[error("échéance du job non atteinte")]
    DeadlineNotReached,
    #[error("motif d'échec vide")]
    EmptyFailureReason,
    #[error("tentatives épuisées pour la tâche {task} ({attempts}/{max})")]
    AttemptsExhausted {
        task: TaskId,
        attempts: u32,
        max: u32,
    },
}

fn parse_identifier(kind: &'static str, value: impl Into<String>) -> Result<String, JobError> {
    let value = value.into();
    if value.is_empty()
        || value.len() > MAX_JOB_ID_LEN
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(JobError::InvalidId { kind, value });
    }
    Ok(value)
}

fn validate_label(field: &'static str, value: &str) -> Result<(), JobError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(JobError::EmptyField(field));
    }
    if value.len() > MAX_JOB_NAME_LEN {
        return Err(JobError::FieldTooLong(field));
    }
    if value.chars().any(char::is_control) {
        return Err(JobError::ControlCharacter(field));
    }
    Ok(())
}

fn validate_node(field: &'static str, value: &str) -> Result<(), JobError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(JobError::EmptyField(field));
    }
    if value.len() > MAX_JOB_NAME_LEN {
        return Err(JobError::FieldTooLong(field));
    }
    if value.chars().any(char::is_control) {
        return Err(JobError::ControlCharacter(field));
    }
    Ok(())
}

macro_rules! identifier_type {
    ($name:ident, $kind:literal) => {
        /// Identifiant validé à la construction et à la désérialisation.
        ///
        /// Le générateur vit dans la couche qui crée l'objet (la gateway), pas
        /// ici : `core` ne dépend pas d'une source d'aléa pour ce type.
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn parse(value: impl Into<String>) -> Result<Self, JobError> {
                Ok(Self(parse_identifier($kind, value)?))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = JobError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::parse(value)
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

identifier_type!(PoolId, "pool");
identifier_type!(JobId, "job");

/// Pool privé : identité, nom, propriétaire et membres autorisés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pool {
    pub id: PoolId,
    pub name: String,
    pub owner: String,
    pub created_at: u64,
    /// `node_id` explicitement admis. Retirer un membre est la révocation côté
    /// pool ; le nœud peut toujours exister, il ne reçoit plus de travail ici.
    pub members: Vec<String>,
}

impl Pool {
    pub fn new(
        id: PoolId,
        name: impl Into<String>,
        owner: impl Into<String>,
        now: u64,
    ) -> Result<Self, JobError> {
        let name = name.into();
        let owner = owner.into();
        validate_label("name", &name)?;
        validate_label("owner", &owner)?;
        Ok(Self {
            id,
            name: name.trim().to_string(),
            owner: owner.trim().to_string(),
            created_at: now,
            members: Vec::new(),
        })
    }

    pub fn is_member(&self, node_id: &str) -> bool {
        self.members.iter().any(|member| member == node_id)
    }

    /// Ajoute un membre. Rend `false` s'il était déjà présent : l'opération est
    /// idempotente, jamais une duplication silencieuse.
    pub fn add_member(&mut self, node_id: &str) -> Result<bool, JobError> {
        validate_node("member", node_id)?;
        if self.is_member(node_id) {
            return Ok(false);
        }
        self.members.push(node_id.to_string());
        self.members.sort();
        Ok(true)
    }

    /// Retire un membre. Rend `true` s'il a réellement été retiré.
    pub fn revoke_member(&mut self, node_id: &str) -> bool {
        let before = self.members.len();
        self.members.retain(|member| member != node_id);
        self.members.len() != before
    }
}

/// Politique de retry bornée. Le délai est exponentiel et plafonné ; le jitter
/// est appliqué par l'ordonnanceur qui possède une source d'aléa, jamais ici,
/// pour que le modèle reste pur et testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 1,
            base_delay_ms: 1_000,
            max_delay_ms: 60_000,
        }
    }
}

impl RetryPolicy {
    fn validate(&self) -> Result<(), JobError> {
        if self.max_attempts == 0 || self.max_attempts > MAX_JOB_ATTEMPTS {
            return Err(JobError::InvalidRetryPolicy("max_attempts hors bornes"));
        }
        if self.base_delay_ms == 0 || self.base_delay_ms > MAX_RETRY_BASE_MS {
            return Err(JobError::InvalidRetryPolicy("base_delay_ms hors bornes"));
        }
        if self.max_delay_ms < self.base_delay_ms || self.max_delay_ms > MAX_RETRY_DELAY_MS {
            return Err(JobError::InvalidRetryPolicy("max_delay_ms hors bornes"));
        }
        Ok(())
    }

    /// Délai avant la tentative `attempt` (1 = premier retry), exponentiel et
    /// plafonné. Aucun jitter : l'appelant ajoute le sien, borné.
    pub fn delay_ms(&self, attempt: u32) -> u64 {
        let exponent = attempt.saturating_sub(1).min(20);
        let factor = 1u64 << exponent;
        self.base_delay_ms
            .saturating_mul(factor)
            .min(self.max_delay_ms)
    }
}

/// Contrat de sortie : ce que le job doit produire, et rien d'autre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputContract {
    /// Chemins relatifs attendus dans le manifeste de sortie.
    pub expected_paths: Vec<String>,
    pub max_output_bytes: u64,
}

impl OutputContract {
    fn validate(&self) -> Result<(), JobError> {
        if self.expected_paths.is_empty() {
            return Err(JobError::InvalidOutputContract("aucun chemin attendu"));
        }
        if self.expected_paths.len() > MAX_OUTPUT_PATHS {
            return Err(JobError::InvalidOutputContract("trop de chemins attendus"));
        }
        if self.max_output_bytes == 0 {
            return Err(JobError::InvalidOutputContract(
                "max_output_bytes doit être positif",
            ));
        }
        for path in &self.expected_paths {
            validate_output_path(path)?;
        }
        let mut unique = self.expected_paths.clone();
        unique.sort();
        unique.dedup();
        if unique.len() != self.expected_paths.len() {
            return Err(JobError::InvalidOutputContract("chemin dupliqué"));
        }
        Ok(())
    }
}

/// Refuse un chemin absolu, une traversée `..`, un caractère de contrôle ou un
/// chemin vide. Un manifeste de sortie ne doit jamais pouvoir écrire hors de
/// l'espace de travail du job.
fn validate_output_path(path: &str) -> Result<(), JobError> {
    if path.is_empty() || path.len() > MAX_OUTPUT_PATH_LEN {
        return Err(JobError::InvalidOutputContract("chemin vide ou trop long"));
    }
    if path.chars().any(char::is_control) {
        return Err(JobError::InvalidOutputContract(
            "caractère de contrôle dans un chemin",
        ));
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Err(JobError::InvalidOutputContract("chemin absolu refusé"));
    }
    if path
        .split(['/', '\\'])
        .any(|component| component == ".." || component.is_empty())
    {
        return Err(JobError::InvalidOutputContract(
            "traversée ou composant vide refusé",
        ));
    }
    Ok(())
}

/// Spécification complète d'un job batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobSpec {
    pub id: JobId,
    pub pool_id: PoolId,
    pub owner: String,
    pub name: String,
    /// Digest BLAKE3 de la charge immuable (64 hex). Un job ne désigne jamais
    /// une charge par un nom mutable.
    pub workload_digest: String,
    /// Une tâche indépendante par shard. Les `TaskSpec` gardent leurs propres
    /// identifiants et contraintes ; la politique de retry du job doit
    /// concorder avec la leur pour éviter deux sources de vérité.
    pub tasks: Vec<TaskSpec>,
    pub retry: RetryPolicy,
    pub output_contract: OutputContract,
}

impl JobSpec {
    /// Valide le job à l'instant `now`. Une tâche dont l'échéance est déjà
    /// passée est refusée, comme une charge sans digest ou un chemin de sortie
    /// qui sortirait du workspace.
    pub fn validate(&self, now: u64) -> Result<(), JobError> {
        validate_label("owner", &self.owner)?;
        validate_label("name", &self.name)?;
        if self.workload_digest.len() != 64
            || !self
                .workload_digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(JobError::InvalidWorkloadDigest);
        }
        if self.tasks.is_empty() {
            return Err(JobError::NoTasks);
        }
        if self.tasks.len() > MAX_JOB_TASKS {
            return Err(JobError::TooManyTasks {
                count: self.tasks.len(),
            });
        }
        self.retry.validate()?;
        self.output_contract.validate()?;

        let mut seen = std::collections::HashSet::new();
        for task in &self.tasks {
            if !seen.insert(task.id.clone()) {
                return Err(JobError::DuplicateTask(task.id.clone()));
            }
            if task.constraints.max_attempts != self.retry.max_attempts {
                return Err(JobError::RetryPolicyMismatch {
                    task: task.id.clone(),
                    task_attempts: task.constraints.max_attempts,
                    job_attempts: self.retry.max_attempts,
                });
            }
            task.validate(now).map_err(|source| JobError::InvalidTask {
                task: task.id.clone(),
                source,
            })?;
        }
        Ok(())
    }

    /// Échéance du job : la plus proche échéance de tâche. Un job ne survit
    /// jamais à sa première tâche expirée.
    pub fn deadline_unix(&self) -> u64 {
        self.tasks
            .iter()
            .map(|task| task.constraints.deadline_unix)
            .min()
            .unwrap_or(u64::MAX)
    }
}

/// État du job, aligné sur la machine à états du reset §4.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Created,
    Validating,
    Queued,
    Leased,
    Accepted,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Expired,
    RetryWait,
}

impl JobState {
    pub const ALL: [Self; 11] = [
        Self::Created,
        Self::Validating,
        Self::Queued,
        Self::Leased,
        Self::Accepted,
        Self::Running,
        Self::Succeeded,
        Self::Failed,
        Self::Cancelled,
        Self::Expired,
        Self::RetryWait,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Validating => "validating",
            Self::Queued => "queued",
            Self::Leased => "leased",
            Self::Accepted => "accepted",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::RetryWait => "retry_wait",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "created" => Some(Self::Created),
            "validating" => Some(Self::Validating),
            "queued" => Some(Self::Queued),
            "leased" => Some(Self::Leased),
            "accepted" => Some(Self::Accepted),
            "running" => Some(Self::Running),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            "expired" => Some(Self::Expired),
            "retry_wait" => Some(Self::RetryWait),
            _ => None,
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Cancelled | Self::Expired
        )
    }

    /// Transitions autorisées. `Expired` n'est accessible qu'après l'échéance,
    /// vérifiée par [`JobRecord::expire`].
    pub fn allowed_transitions(self) -> &'static [JobState] {
        use JobState::*;
        match self {
            Created => &[Validating, Cancelled],
            Validating => &[Queued, Failed, Cancelled],
            Queued => &[Leased, Cancelled, Expired],
            Leased => &[Accepted, RetryWait, Failed, Cancelled, Expired],
            Accepted => &[Running, RetryWait, Failed, Cancelled, Expired],
            // `Queued` est la sortie normale d'un lot multi-tâches : la tâche
            // courante est terminée, la suivante attend son bail.
            Running => &[Succeeded, Queued, RetryWait, Failed, Cancelled, Expired],
            RetryWait => &[Queued, Failed, Cancelled, Expired],
            Succeeded | Failed | Cancelled | Expired => &[],
        }
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        self.allowed_transitions().contains(&next)
    }
}

impl std::fmt::Display for JobState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Issue d'une tentative. `Active` tant que le bail court.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptOutcome {
    Active,
    Succeeded,
    Failed,
    LeaseLost,
    Cancelled,
}

/// Termes temporels d'un bail, regroupés pour que la construction reste
/// lisible (numéro de tentative, émission, durée).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseTerms {
    pub attempt: u32,
    pub issued_at: u64,
    pub ttl_secs: u64,
}

/// Bail d'une tâche à un worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskLease {
    /// Identifiant fourni par l'ordonnanceur (hex 32+). `core` ne génère pas
    /// d'aléa pour ce type.
    pub id: String,
    pub job_id: JobId,
    pub pool_id: PoolId,
    pub task_id: TaskId,
    pub worker: String,
    pub attempt: u32,
    pub issued_at: u64,
    pub expires_at: u64,
}

impl TaskLease {
    pub fn new(
        id: impl Into<String>,
        job_id: JobId,
        pool_id: PoolId,
        task_id: TaskId,
        worker: impl Into<String>,
        terms: LeaseTerms,
    ) -> Result<Self, JobError> {
        let id = id.into();
        let worker = worker.into();
        if id.is_empty()
            || id.len() > 128
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(JobError::InvalidId {
                kind: "bail",
                value: id,
            });
        }
        validate_node("worker", &worker)?;
        if terms.attempt == 0 || terms.ttl_secs == 0 || terms.ttl_secs > MAX_LEASE_TTL_SECS {
            return Err(JobError::InvalidRetryPolicy("bail hors bornes"));
        }
        Ok(Self {
            id,
            job_id,
            pool_id,
            task_id,
            worker: worker.trim().to_string(),
            attempt: terms.attempt,
            issued_at: terms.issued_at,
            expires_at: terms.issued_at.saturating_add(terms.ttl_secs),
        })
    }

    pub fn is_expired(&self, now: u64) -> bool {
        now >= self.expires_at
    }
}

/// Une tentative d'exécution, séparée de l'identité logique de la tâche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttemptRecord {
    pub task_id: TaskId,
    pub attempt: u32,
    pub worker: String,
    pub lease_id: String,
    pub started_at: u64,
    pub ended_at: Option<u64>,
    pub outcome: AttemptOutcome,
}

/// Un job et son état courant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRecord {
    pub spec: JobSpec,
    pub state: JobState,
    pub created_at: u64,
    pub updated_at: u64,
    /// État logique par tâche, indexé par identifiant stable.
    pub task_states: BTreeMap<String, TaskState>,
    /// Historique des tentatives. Une tâche réessayée garde son identité et
    /// gagne une ligne ; elle n'est jamais dupliquée en une « nouvelle » tâche.
    pub attempts: Vec<AttemptRecord>,
    pub active_lease: Option<TaskLease>,
    /// Instant auquel une tâche en `RETRY_WAIT` redevient ordonnançable.
    pub retry_at: Option<u64>,
    pub last_error: Option<String>,
}

impl JobRecord {
    /// Crée un job à l'état `created` après validation complète de sa spec.
    pub fn new(spec: JobSpec, now: u64) -> Result<Self, JobError> {
        spec.validate(now)?;
        let task_states = spec
            .tasks
            .iter()
            .map(|task| (task.id.as_str().to_string(), TaskState::Created))
            .collect();
        Ok(Self {
            spec,
            state: JobState::Created,
            created_at: now,
            updated_at: now,
            task_states,
            attempts: Vec::new(),
            active_lease: None,
            retry_at: None,
            last_error: None,
        })
    }

    fn advance(&mut self, next: JobState, now: u64) -> Result<(), JobError> {
        if self.state.is_terminal() {
            return Err(JobError::TerminalState(self.state));
        }
        if !self.state.can_transition_to(next) {
            return Err(JobError::IllegalTransition {
                from: self.state,
                to: next,
            });
        }
        self.state = next;
        self.updated_at = now;
        Ok(())
    }

    fn set_all_tasks(&mut self, state: TaskState) {
        for value in self.task_states.values_mut() {
            *value = state;
        }
    }

    fn task_spec(&self, task_id: &str) -> Result<&TaskSpec, JobError> {
        self.spec
            .tasks
            .iter()
            .find(|task| task.id.as_str() == task_id)
            .ok_or_else(|| JobError::UnknownTask(task_id.to_string()))
    }

    fn attempts_for(&self, task_id: &TaskId) -> u32 {
        self.attempts
            .iter()
            .filter(|attempt| &attempt.task_id == task_id)
            .count() as u32
    }

    /// `created → validating`, puis validation des tâches déjà faite à la
    /// construction. Les tâches passent à `validated`.
    pub fn validate(&mut self, now: u64) -> Result<(), JobError> {
        self.advance(JobState::Validating, now)?;
        self.set_all_tasks(TaskState::Validated);
        Ok(())
    }

    /// `validating → queued`. Les tâches deviennent `published` (en attente
    /// d'assignation).
    pub fn queue(&mut self, now: u64) -> Result<(), JobError> {
        self.advance(JobState::Queued, now)?;
        self.set_all_tasks(TaskState::Published);
        self.retry_at = None;
        Ok(())
    }

    /// `queued` ou `retry_wait → leased`. Le bail doit viser ce job, une tâche
    /// existante, un worker non vide, ne pas être expiré et porter le numéro de
    /// tentative suivant. Un second bail concurrent est refusé.
    pub fn lease(&mut self, lease: TaskLease, now: u64) -> Result<(), JobError> {
        if lease.job_id != self.spec.id {
            return Err(JobError::LeaseNotForThisJob);
        }
        if lease.pool_id != self.spec.pool_id {
            return Err(JobError::LeaseNotForThisJob);
        }
        let task = self.task_spec(lease.task_id.as_str())?;
        let task_state = self
            .task_states
            .get(lease.task_id.as_str())
            .copied()
            .ok_or_else(|| JobError::UnknownTask(lease.task_id.to_string()))?;
        if !matches!(task_state, TaskState::Published | TaskState::Running) {
            return Err(JobError::IllegalTransition {
                from: self.state,
                to: JobState::Leased,
            });
        }
        if lease.is_expired(now) {
            return Err(JobError::LeaseExpired);
        }
        let attempts = self.attempts_for(&lease.task_id);
        if lease.attempt != attempts + 1 {
            return Err(JobError::AttemptsExhausted {
                task: lease.task_id.clone(),
                attempts: lease.attempt,
                max: attempts,
            });
        }
        if attempts >= task.constraints.max_attempts {
            return Err(JobError::AttemptsExhausted {
                task: lease.task_id.clone(),
                attempts,
                max: task.constraints.max_attempts,
            });
        }
        // Un seul bail actif à la fois par job : c'est le premier ordonnanceur
        // volontairement simple. Le multi-tâche parallèle viendra après la
        // preuve à deux machines, pas avant.
        if let Some(active) = &self.active_lease {
            if !active.is_expired(now) {
                return Err(JobError::IllegalTransition {
                    from: self.state,
                    to: JobState::Leased,
                });
            }
        }
        self.advance(JobState::Leased, now)?;
        self.attempts.push(AttemptRecord {
            task_id: lease.task_id.clone(),
            attempt: lease.attempt,
            worker: lease.worker.clone(),
            lease_id: lease.id.clone(),
            started_at: now,
            ended_at: None,
            outcome: AttemptOutcome::Active,
        });
        self.task_states
            .insert(lease.task_id.as_str().to_string(), TaskState::Assigned);
        self.active_lease = Some(lease);
        self.retry_at = None;
        Ok(())
    }

    /// Acquittement explicite : `leased → accepted`. Le worker doit être celui
    /// du bail, et le bail ne doit pas être expiré.
    pub fn acknowledge(&mut self, worker: &str, now: u64) -> Result<(), JobError> {
        let lease = self.active_lease.clone().ok_or(JobError::NoActiveLease)?;
        if lease.worker != worker {
            return Err(JobError::LeaseWorkerMismatch {
                expected: lease.worker.clone(),
                got: worker.to_string(),
            });
        }
        if lease.is_expired(now) {
            return Err(JobError::LeaseExpired);
        }
        self.advance(JobState::Accepted, now)?;
        self.task_states
            .insert(lease.task_id.as_str().to_string(), TaskState::Accepted);
        Ok(())
    }

    /// `accepted → running`. La transition est vérifiée avant le bail : un job
    /// qui ne peut pas démarrer nomme les deux états, pas un bail manquant.
    pub fn start(&mut self, now: u64) -> Result<(), JobError> {
        if self.state.is_terminal() {
            return Err(JobError::TerminalState(self.state));
        }
        if !self.state.can_transition_to(JobState::Running) {
            return Err(JobError::IllegalTransition {
                from: self.state,
                to: JobState::Running,
            });
        }
        let lease = self.active_lease.clone().ok_or(JobError::NoActiveLease)?;
        if lease.is_expired(now) {
            return Err(JobError::LeaseExpired);
        }
        self.advance(JobState::Running, now)?;
        self.task_states
            .insert(lease.task_id.as_str().to_string(), TaskState::Running);
        Ok(())
    }

    /// Termine la tâche en cours avec succès. Si toutes les tâches logiques ont
    /// réussi, le job passe `succeeded` ; sinon il revient en file.
    pub fn complete_task(&mut self, task_id: &str, now: u64) -> Result<(), JobError> {
        self.finish_active(AttemptOutcome::Succeeded, now)?;
        self.task_states
            .insert(task_id.to_string(), TaskState::Succeeded);
        let all_done = self
            .task_states
            .values()
            .all(|state| *state == TaskState::Succeeded);
        if all_done {
            self.advance(JobState::Succeeded, now)?;
        } else {
            self.advance(JobState::Queued, now)?;
        }
        Ok(())
    }

    /// Échoue la tentative courante. S'il reste des tentatives à la tâche, le
    /// job passe `retry_wait` avec un instant de reprise calculé ; sinon il
    /// échoue définitivement.
    pub fn fail_task(
        &mut self,
        task_id: &str,
        reason: impl Into<String>,
        now: u64,
    ) -> Result<(), JobError> {
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(JobError::EmptyFailureReason);
        }
        let task = self.task_spec(task_id)?.clone();
        self.finish_active(AttemptOutcome::Failed, now)?;
        self.last_error = Some(reason);
        let attempts = self.attempts_for(&task.id);
        if attempts < task.constraints.max_attempts {
            self.advance(JobState::RetryWait, now)?;
            self.task_states
                .insert(task_id.to_string(), TaskState::Published);
            let delay_ms = self.spec.retry.delay_ms(attempts.max(1));
            self.retry_at = Some(now.saturating_add(delay_ms.div_ceil(1_000)));
            Ok(())
        } else {
            self.task_states
                .insert(task_id.to_string(), TaskState::Failed);
            self.advance(JobState::Failed, now)
        }
    }

    fn finish_active(&mut self, outcome: AttemptOutcome, now: u64) -> Result<(), JobError> {
        let lease = self.active_lease.take().ok_or(JobError::NoActiveLease)?;
        if let Some(attempt) = self
            .attempts
            .iter_mut()
            .find(|attempt| attempt.lease_id == lease.id)
        {
            attempt.outcome = outcome;
            attempt.ended_at = Some(now);
        }
        Ok(())
    }

    /// Rend une tâche `retry_wait` de nouveau ordonnçable une fois le délai
    /// écoulé : `retry_wait → queued`. Rend `false` si le délai court encore.
    pub fn retry_ready(&mut self, now: u64) -> Result<bool, JobError> {
        if self.state != JobState::RetryWait {
            return Ok(false);
        }
        let ready_at = self.retry_at.unwrap_or(now);
        if now < ready_at {
            return Ok(false);
        }
        self.advance(JobState::Queued, now)?;
        self.retry_at = None;
        Ok(true)
    }

    /// Expire le bail courant. La tentative est marquée `lease_lost` et la
    /// tâche repart en retry si elle a des tentatives restantes, sinon le job
    /// échoue explicitement. Rend `true` si un bail a réellement expiré.
    pub fn lease_expired(&mut self, now: u64) -> Result<bool, JobError> {
        let Some(lease) = self.active_lease.clone() else {
            return Ok(false);
        };
        if !lease.is_expired(now) {
            return Ok(false);
        }
        self.finish_active(AttemptOutcome::LeaseLost, now)?;
        let task = self.task_spec(lease.task_id.as_str())?.clone();
        self.last_error = Some(format!("bail {} expiré sans résultat", lease.id));
        let attempts = self.attempts_for(&task.id);
        if attempts < task.constraints.max_attempts {
            self.advance(JobState::RetryWait, now)?;
            self.task_states
                .insert(lease.task_id.as_str().to_string(), TaskState::Published);
            let delay_ms = self.spec.retry.delay_ms(attempts.max(1));
            self.retry_at = Some(now.saturating_add(delay_ms.div_ceil(1_000)));
        } else {
            self.task_states
                .insert(lease.task_id.as_str().to_string(), TaskState::Failed);
            self.advance(JobState::Failed, now)?;
        }
        Ok(true)
    }

    pub fn cancel(&mut self, now: u64) -> Result<(), JobError> {
        let cancelled_lease = self.active_lease.as_ref().map(|lease| lease.id.clone());
        if let Some(lease_id) = cancelled_lease {
            if let Some(attempt) = self
                .attempts
                .iter_mut()
                .find(|attempt| attempt.lease_id == lease_id)
            {
                attempt.outcome = AttemptOutcome::Cancelled;
                attempt.ended_at = Some(now);
            }
        }
        self.active_lease = None;
        self.advance(JobState::Cancelled, now)?;
        self.set_all_tasks(TaskState::Cancelled);
        Ok(())
    }

    /// Expire le job **seulement** si l'échéance de sa tâche la plus proche est
    /// atteinte.
    pub fn expire(&mut self, now: u64) -> Result<(), JobError> {
        if now < self.spec.deadline_unix() {
            return Err(JobError::DeadlineNotReached);
        }
        self.active_lease = None;
        self.advance(JobState::Expired, now)?;
        self.set_all_tasks(TaskState::Expired);
        Ok(())
    }

    pub fn is_expired_at(&self, now: u64) -> bool {
        !self.state.is_terminal() && now >= self.spec.deadline_unix()
    }

    /// Nombre de tentatives déjà enregistrées pour une tâche logique. Sert à
    /// l'ordonnanceur pour numéroter le prochain bail sans exposer `attempts`
    /// en écriture.
    pub fn attempts_for_task(&self, task_id: &str) -> u32 {
        self.attempts
            .iter()
            .filter(|attempt| attempt.task_id.as_str() == task_id)
            .count() as u32
    }

    /// Progression réelle : nombre de tâches logiques réussies sur le total.
    /// Zéro n'est jamais affiché comme un pourcentage inventé : c'est un
    /// compteur de tâches, pas une estimation.
    pub fn tasks_succeeded(&self) -> (usize, usize) {
        let succeeded = self
            .task_states
            .values()
            .filter(|state| **state == TaskState::Succeeded)
            .count();
        (succeeded, self.task_states.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::{generate_keypair, node_id_from_sign_pk_hex};
    use crate::task::{TaskConstraints, TaskId, TaskKind, TaskPermissions, TaskRequirements};

    const NOW: u64 = 1_800_000_000;

    fn task(id: &str, attempts: u32, deadline: u64) -> TaskSpec {
        TaskSpec {
            id: TaskId::parse(id).unwrap(),
            owner: "owner-node".to_string(),
            kind: TaskKind::Echo,
            input: b"hello".to_vec(),
            requirements: TaskRequirements {
                cpu_cores: 1,
                ram_bytes: 64 * 1024 * 1024,
                storage_bytes: 0,
                gpu_vram_bytes: 0,
            },
            constraints: TaskConstraints {
                deadline_unix: deadline,
                max_attempts: attempts,
                permissions: TaskPermissions::default(),
            },
        }
    }

    fn spec() -> JobSpec {
        JobSpec {
            id: JobId::parse("job_0123456789abcdef0123456789abcdef").unwrap(),
            pool_id: PoolId::parse("pool_lab").unwrap(),
            owner: "owner-node".to_string(),
            name: "sample batch".to_string(),
            workload_digest: "ab".repeat(32),
            tasks: vec![task("task_a", 2, NOW + 600)],
            retry: RetryPolicy {
                max_attempts: 2,
                base_delay_ms: 1_000,
                max_delay_ms: 60_000,
            },
            output_contract: OutputContract {
                expected_paths: vec!["out/result.txt".to_string()],
                max_output_bytes: 64 * 1024,
            },
        }
    }

    fn job() -> JobRecord {
        let mut job = JobRecord::new(spec(), NOW).unwrap();
        job.validate(NOW).unwrap();
        job.queue(NOW).unwrap();
        job
    }

    fn worker() -> String {
        let keypair = generate_keypair().unwrap();
        node_id_from_sign_pk_hex(&keypair.verifier.public_key().to_hex()).unwrap()
    }

    fn lease_for(job: &JobRecord, attempt: u32, now: u64) -> TaskLease {
        TaskLease::new(
            "lease_0001",
            job.spec.id.clone(),
            job.spec.pool_id.clone(),
            job.spec.tasks[0].id.clone(),
            worker(),
            LeaseTerms {
                attempt,
                issued_at: now,
                ttl_secs: 60,
            },
        )
        .unwrap()
    }

    #[test]
    fn pool_membership_is_explicit_and_idempotent() {
        let mut pool =
            Pool::new(PoolId::parse("pool_lab").unwrap(), "lab", "owner-node", NOW).unwrap();
        assert!(!pool.is_member("node-a"));
        assert!(pool.add_member("node-a").unwrap());
        assert!(!pool.add_member("node-a").unwrap(), "ajout idempotent");
        assert_eq!(pool.members, vec!["node-a".to_string()]);
        assert!(pool.revoke_member("node-a"));
        assert!(!pool.is_member("node-a"));
        assert!(!pool.revoke_member("node-a"), "retrait idempotent");
    }

    #[test]
    fn pool_refuses_empty_and_control_characters() {
        let id = PoolId::parse("pool_lab").unwrap();
        assert_eq!(
            Pool::new(id.clone(), "  ", "owner", NOW).unwrap_err(),
            JobError::EmptyField("name")
        );
        assert_eq!(
            Pool::new(id, "lab\nname", "owner", NOW).unwrap_err(),
            JobError::ControlCharacter("name")
        );
        let mut pool = Pool::new(PoolId::parse("pool_lab").unwrap(), "lab", "owner", NOW).unwrap();
        assert_eq!(
            pool.add_member("node\0a").unwrap_err(),
            JobError::ControlCharacter("member")
        );
    }

    #[test]
    fn lifecycle_reaches_success_in_order() {
        let mut job = job();
        assert_eq!(job.state, JobState::Queued);
        assert_eq!(job.task_states["task_a"], TaskState::Published);

        let node = worker();
        let mut lease = lease_for(&job, 1, NOW);
        lease.worker = node.clone();
        job.lease(lease, NOW).unwrap();
        assert_eq!(job.state, JobState::Leased);
        assert_eq!(job.task_states["task_a"], TaskState::Assigned);

        job.acknowledge(&node, NOW + 1).unwrap();
        assert_eq!(job.state, JobState::Accepted);
        job.start(NOW + 2).unwrap();
        assert_eq!(job.state, JobState::Running);
        job.complete_task("task_a", NOW + 3).unwrap();

        assert_eq!(job.state, JobState::Succeeded);
        assert_eq!(job.tasks_succeeded(), (1, 1));
        assert_eq!(job.attempts.len(), 1);
        assert_eq!(job.attempts[0].outcome, AttemptOutcome::Succeeded);
        assert!(job.active_lease.is_none());
        assert!(job.state.is_terminal());
    }

    #[test]
    fn illegal_transition_names_both_states() {
        let mut job = JobRecord::new(spec(), NOW).unwrap();
        let error = job.start(NOW + 1).unwrap_err();
        assert_eq!(
            error,
            JobError::IllegalTransition {
                from: JobState::Created,
                to: JobState::Running
            }
        );
        assert_eq!(job.state, JobState::Created, "l'état n'a pas bougé");
    }

    #[test]
    fn terminal_state_is_immutable() {
        let mut job = job();
        job.cancel(NOW + 1).unwrap();
        assert_eq!(job.state, JobState::Cancelled);
        assert_eq!(
            job.queue(NOW + 2).unwrap_err(),
            JobError::TerminalState(JobState::Cancelled)
        );
    }

    #[test]
    fn acknowledge_requires_the_leased_worker() {
        let mut job = job();
        let mut lease = lease_for(&job, 1, NOW);
        lease.worker = "node-a".to_string();
        job.lease(lease, NOW).unwrap();
        assert_eq!(
            job.acknowledge("node-b", NOW + 1).unwrap_err(),
            JobError::LeaseWorkerMismatch {
                expected: "node-a".to_string(),
                got: "node-b".to_string()
            }
        );
        assert_eq!(job.state, JobState::Leased);
    }

    #[test]
    fn second_concurrent_lease_is_refused() {
        let mut job = job();
        job.lease(lease_for(&job, 1, NOW), NOW).unwrap();
        let mut second = lease_for(&job, 1, NOW + 1);
        second.id = "lease_0002".to_string();
        assert_eq!(
            second.id, "lease_0002",
            "le bail concurrent garde son identité"
        );
        assert_eq!(
            job.lease(second, NOW + 1).unwrap_err(),
            JobError::IllegalTransition {
                from: JobState::Leased,
                to: JobState::Leased
            }
        );
    }

    #[test]
    fn lease_for_another_job_is_refused() {
        let mut job = job();
        let mut lease = lease_for(&job, 1, NOW);
        lease.job_id = JobId::parse("job_other").unwrap();
        assert_eq!(
            job.lease(lease, NOW).unwrap_err(),
            JobError::LeaseNotForThisJob
        );
    }

    #[test]
    fn lease_expiry_moves_to_retry_then_queue() {
        let mut job = job();
        job.lease(lease_for(&job, 1, NOW), NOW).unwrap();
        assert!(!job.lease_expired(NOW + 30).unwrap(), "bail encore valide");
        assert!(job.lease_expired(NOW + 60).unwrap());
        assert_eq!(job.state, JobState::RetryWait);
        assert_eq!(job.task_states["task_a"], TaskState::Published);
        assert_eq!(job.attempts[0].outcome, AttemptOutcome::LeaseLost);
        assert!(job.retry_at.is_some());

        assert!(!job.retry_ready(NOW + 60).unwrap(), "délai non écoulé");
        assert!(job.retry_ready(NOW + 61).unwrap());
        assert_eq!(job.state, JobState::Queued);
    }

    #[test]
    fn retries_are_exhausted_and_then_fail() {
        let mut job = job();
        let node = worker();
        let mut first = lease_for(&job, 1, NOW);
        first.worker = node.clone();
        job.lease(first, NOW).unwrap();
        job.acknowledge(&node, NOW + 1).unwrap();
        job.start(NOW + 2).unwrap();
        job.fail_task("task_a", "boom", NOW + 3).unwrap();
        assert_eq!(job.state, JobState::RetryWait);

        assert!(job.retry_ready(NOW + 4).unwrap());
        let node = worker();
        let mut second = lease_for(&job, 2, NOW + 5);
        second.worker = node.clone();
        second.id = "lease_0002".to_string();
        job.lease(second, NOW + 5).unwrap();
        job.acknowledge(&node, NOW + 6).unwrap();
        job.start(NOW + 7).unwrap();
        job.fail_task("task_a", "boom again", NOW + 8).unwrap();

        assert_eq!(job.state, JobState::Failed);
        assert_eq!(job.task_states["task_a"], TaskState::Failed);
        assert_eq!(job.attempts.len(), 2);
        assert_eq!(job.attempts[1].outcome, AttemptOutcome::Failed);
    }

    #[test]
    fn completed_first_task_requeues_a_multi_task_job() {
        let mut spec = spec();
        spec.tasks = vec![task("task_a", 2, NOW + 600), task("task_b", 2, NOW + 600)];
        let mut job = JobRecord::new(spec, NOW).unwrap();
        job.validate(NOW).unwrap();
        job.queue(NOW).unwrap();

        let node = worker();
        let mut lease = lease_for(&job, 1, NOW);
        lease.worker = node.clone();
        job.lease(lease, NOW).unwrap();
        job.acknowledge(&node, NOW + 1).unwrap();
        job.start(NOW + 2).unwrap();
        job.complete_task("task_a", NOW + 3).unwrap();

        assert_eq!(job.state, JobState::Queued);
        assert_eq!(job.tasks_succeeded(), (1, 2));
        assert_eq!(job.task_states["task_b"], TaskState::Published);
    }

    #[test]
    fn deliverable_contract_refuses_escape_and_duplicates() {
        let mut traversal = spec();
        traversal.output_contract.expected_paths = vec!["../secret".to_string()];
        assert_eq!(
            traversal.validate(NOW).unwrap_err(),
            JobError::InvalidOutputContract("traversée ou composant vide refusé")
        );

        let mut absolute = spec();
        absolute.output_contract.expected_paths = vec!["/etc/passwd".to_string()];
        assert_eq!(
            absolute.validate(NOW).unwrap_err(),
            JobError::InvalidOutputContract("chemin absolu refusé")
        );

        let mut duplicate = spec();
        duplicate.output_contract.expected_paths = vec!["out/a".to_string(), "out/a".to_string()];
        assert_eq!(
            duplicate.validate(NOW).unwrap_err(),
            JobError::InvalidOutputContract("chemin dupliqué")
        );
    }

    #[test]
    fn workload_digest_must_be_64_hexadecimal_characters() {
        let mut invalid = spec();
        invalid.workload_digest = "not-a-digest".to_string();
        assert_eq!(
            invalid.validate(NOW).unwrap_err(),
            JobError::InvalidWorkloadDigest
        );
        invalid.workload_digest = "zz".repeat(32);
        assert_eq!(
            invalid.validate(NOW).unwrap_err(),
            JobError::InvalidWorkloadDigest
        );
    }

    #[test]
    fn retry_policy_must_match_every_task() {
        let mut invalid = spec();
        invalid.retry.max_attempts = 3;
        assert!(matches!(
            invalid.validate(NOW),
            Err(JobError::RetryPolicyMismatch { .. })
        ));
    }

    #[test]
    fn duplicate_task_identifiers_are_refused() {
        let mut invalid = spec();
        invalid.tasks = vec![task("task_a", 2, NOW + 600), task("task_a", 2, NOW + 600)];
        assert!(matches!(
            invalid.validate(NOW),
            Err(JobError::DuplicateTask(_))
        ));
    }

    #[test]
    fn empty_job_is_refused() {
        let mut invalid = spec();
        invalid.tasks.clear();
        assert_eq!(invalid.validate(NOW).unwrap_err(), JobError::NoTasks);
    }

    #[test]
    fn expire_requires_the_job_deadline() {
        let mut job = job();
        assert!(!job.is_expired_at(NOW + 599));
        assert_eq!(
            job.expire(NOW + 599).unwrap_err(),
            JobError::DeadlineNotReached
        );
        assert!(job.is_expired_at(NOW + 600));
        job.expire(NOW + 600).unwrap();
        assert_eq!(job.state, JobState::Expired);
        assert_eq!(job.task_states["task_a"], TaskState::Expired);
    }

    #[test]
    fn backoff_is_exponential_and_capped() {
        let policy = RetryPolicy {
            max_attempts: 8,
            base_delay_ms: 1_000,
            max_delay_ms: 5_000,
        };
        assert_eq!(policy.delay_ms(1), 1_000);
        assert_eq!(policy.delay_ms(2), 2_000);
        assert_eq!(policy.delay_ms(3), 4_000);
        assert_eq!(policy.delay_ms(4), 5_000);
        assert_eq!(policy.delay_ms(99), 5_000);
    }

    #[test]
    fn json_round_trip_preserves_ids_states_and_attempts() {
        let mut job = job();
        job.lease(lease_for(&job, 1, NOW), NOW).unwrap();
        let json = serde_json::to_value(&job).unwrap();
        assert_eq!(json["state"], "leased");
        assert_eq!(json["task_states"]["task_a"], "assigned");
        let decoded: JobRecord = serde_json::from_value(json).unwrap();
        assert_eq!(decoded, job);
    }
}
