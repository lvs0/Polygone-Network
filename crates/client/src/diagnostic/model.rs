use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Identifiant de schéma du rapport. Toute rupture de compatibilité l'incrémente.
pub const SCHEMA: &str = "polygone.diagnostic/1";

/// Longueur maximale d'un champ texte libre recopié du daemon. Au-delà, on
/// tronque : un message d'erreur de 4 Kio n'aide pas au diagnostic.
pub(super) const MAX_TEXT: usize = 512;

// ---------------------------------------------------------------------------
// Structures sérialisées
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct DiagnosticReport {
    pub schema: &'static str,
    pub generated_at: String,
    pub client: ClientInfo,
    pub daemon: DaemonInfo,
    /// Présent seulement si le daemon a répondu à `Status`.
    pub status: Option<StatusInfo>,
    /// Présent seulement si le daemon a répondu à `Ledger`.
    pub ledger: Option<LedgerInfo>,
    /// Refus mesurés indépendamment du ledger (null si indisponibles).
    pub refusals: Option<BTreeMap<String, u64>>,
    pub local: LocalInfo,
    /// Variables `POLYGONE_*` : **présence seule**, jamais la valeur.
    pub environment: Vec<EnvInfo>,
    /// Ce qui n'a pas pu être mesuré. Un diagnostic honnête nomme ses trous.
    pub missing: Vec<String>,
    pub redaction: RedactionInfo,
    /// Chemin réel du répertoire personnel, pour [`Self::lint`]. Jamais sérialisé.
    #[serde(skip)]
    pub(super) home: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct ClientInfo {
    pub version: String,
    pub os: String,
    pub arch: String,
}

#[derive(Debug, Serialize)]
pub struct DaemonInfo {
    pub reachable: bool,
    pub socket: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol_version: Option<u8>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
    /// Message d'erreur déjà rédigé, ou `None` si le contact a réussi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct StatusInfo {
    pub tier: String,
    pub seq: u64,
    pub shrinking: bool,
    pub uptime_secs: u64,
    pub cpu_cores: u32,
    pub ram_bytes: u64,
    pub ram_mb: u64,
    pub bandwidth_mbps: u32,
    pub gpu_free_vram_mb: u32,
    pub max_cpu_percent: u8,
    pub max_ram_percent: u8,
    pub max_bandwidth_percent: u8,
    pub max_gpu_percent: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ram_capacity: Option<CapacityInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage_capacity: Option<CapacityInfo>,
}

#[derive(Debug, Serialize)]
pub struct CapacityInfo {
    pub measured_bytes: u64,
    pub reservable_bytes: u64,
    pub enforced_bytes: u64,
    /// Vrai seulement si l'OS contraint réellement tout le réservable.
    pub enforced_by_os: bool,
}

#[derive(Debug, Serialize)]
pub struct LedgerInfo {
    pub active_grants: usize,
    pub reserved_ram_bytes: u64,
    pub reserved_cpu_cores: u32,
    pub reserved_storage_bytes: u64,
    pub grants: Vec<GrantInfo>,
}

#[derive(Debug, Serialize)]
pub struct GrantInfo {
    /// Tronqué : un identifiant suffit à corréler, le reste n'informe pas.
    pub allocation_id: String,
    pub cpu_cores: u32,
    pub ram_bytes: u64,
    pub storage_bytes: u64,
    /// Échéance en secondes Unix ; `0` = bail sans échéance.
    pub expires_at: i64,
}

#[derive(Debug, Serialize)]
pub struct LocalInfo {
    pub dir: String,
    pub identity: IdentityInfo,
    pub peers: PeersInfo,
    pub received_files: CountInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_state: Option<NodeStateInfo>,
    pub config: ConfigInfo,
    /// Fichiers connus du répertoire d'état : présence et taille, jamais le contenu.
    pub files: Vec<FileInfo>,
}

#[derive(Debug, Serialize)]
pub struct IdentityInfo {
    pub present: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_id: Option<String>,
    /// Dernière rotation de clef de signature, si elle a eu lieu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotated_at_unix: Option<u64>,
    /// Nombre de clefs révoquées, pas leur liste.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revoked_keys: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct PeersInfo {
    pub present: bool,
    pub count: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct CountInfo {
    pub present: bool,
    pub count: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct NodeStateInfo {
    pub status: String,
    /// Âge du dernier battement : la fraîcheur, pas l'heure absolue.
    pub age_secs: u64,
    pub has_allocation: bool,
    pub served_blocks: u64,
    pub served_bytes: u64,
    pub connections_accepted: u64,
    pub connections_refused: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConfigInfo {
    pub present: bool,
    /// Noms de clefs de premier niveau uniquement — aucune valeur arbitraire.
    pub keys: Vec<String>,
    /// Sous-ensemble sûr : seuils numériques et booléens.
    pub limits: BTreeMap<String, Value>,
}

#[derive(Debug, Serialize)]
pub struct FileInfo {
    pub name: String,
    pub present: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct EnvInfo {
    pub name: String,
    pub set: bool,
}

#[derive(Debug, Serialize)]
pub struct RedactionInfo {
    pub applied: bool,
    pub rules: Vec<&'static str>,
}
