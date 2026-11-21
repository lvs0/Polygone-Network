use super::model::*;
use super::redact::{is_secret_key, redact_path, redact_text};
use super::time::{now_unix, rfc3339_utc};
use polygoned::socket::{Capacity, LedgerEntry, Reply};
use polygoned::DaemonClient;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

/// Répertoire personnel courant, ou `.` si l'environnement n'en fournit pas.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Construit le rapport complet. Ne panique jamais : chaque mesure absente est
/// consignée dans `missing` ou laisse son `Option` à `None`.
pub fn build(home: &Path, socket: &Path) -> DiagnosticReport {
    let dir = home.join(".polygone");
    let mut missing = Vec::new();

    // --- identité (champs publics uniquement) ------------------------------
    let identity_path = dir.join("identity.json");
    let identity = read_identity(&identity_path);
    let identity_info = match &identity {
        Some(id) => IdentityInfo {
            present: true,
            // Dérivé de la clef PUBLIQUE de signature : rien de secret ne sort.
            node_id: polygone_core::sign::node_id_from_sign_pk_hex(&id.sign_pk_hex),
            short_id: (!id.kem_pk_hex.is_empty()).then(|| id.kem_pk_hex.chars().take(8).collect()),
            rotated_at_unix: id.rotated_at_unix,
            revoked_keys: Some(id.revoked_sign_pk_hex.len()),
        },
        None => {
            missing.push("identité : absente ou illisible".into());
            IdentityInfo {
                present: false,
                node_id: None,
                short_id: None,
                rotated_at_unix: None,
                revoked_keys: None,
            }
        }
    };

    // --- daemon ------------------------------------------------------------
    let mut daemon = DaemonInfo {
        reachable: false,
        socket: redact_path(socket, home),
        version: None,
        platform: None,
        tier: None,
        protocol_version: None,
        capabilities: Vec::new(),
        error: None,
    };
    let mut status = None;
    let mut ledger = None;
    let mut refusals = None;

    match DaemonClient::connect(socket) {
        Ok(mut client) => {
            let hello = client.hello_info();
            daemon.reachable = true;
            daemon.version = Some(redact_text(&hello.daemon_version, home));
            daemon.platform = Some(redact_text(&hello.platform, home));
            daemon.tier = Some(redact_text(&hello.tier, home));
            daemon.protocol_version = Some(hello.protocol_version);
            daemon.capabilities = hello
                .capabilities
                .iter()
                .map(|c| redact_text(c, home))
                .collect();

            match client.status() {
                Ok(Reply::Status {
                    tier,
                    seq,
                    max_cpu_percent,
                    max_ram_percent,
                    max_bandwidth_percent,
                    max_gpu_percent,
                    ram_bytes,
                    ram_mb,
                    bandwidth_mbps,
                    cpu_cores,
                    gpu_free_vram_mb,
                    shrinking,
                    uptime_secs,
                    ram_capacity,
                    storage_capacity,
                    ..
                }) => {
                    status = Some(StatusInfo {
                        tier: redact_text(&tier, home),
                        seq,
                        shrinking,
                        uptime_secs,
                        cpu_cores,
                        ram_bytes,
                        ram_mb,
                        bandwidth_mbps,
                        gpu_free_vram_mb,
                        max_cpu_percent,
                        max_ram_percent,
                        max_bandwidth_percent,
                        max_gpu_percent,
                        ram_capacity: ram_capacity.map(|c| capacity_info(*c)),
                        storage_capacity: storage_capacity.map(|c| capacity_info(*c)),
                    });
                }
                Ok(other) => {
                    daemon.error = Some(format!("statut inattendu : {}", reply_kind(&other)));
                    missing.push("statut du daemon : réponse inattendue".into());
                }
                Err(e) => {
                    daemon.error = Some(redact_text(&e.to_string(), home));
                    missing.push("statut du daemon : illisible".into());
                }
            }

            // Le ledger et les refus sont deux instantanés du même serveur. Si
            // le ledger échoue, `Refusals` peut encore répondre : on tente les
            // deux, on ne déduit jamais l'un de l'autre.
            match client.ledger() {
                Ok(Reply::Ledger {
                    grants,
                    reserved_ram_bytes,
                    reserved_cpu_cores,
                    reserved_storage_bytes,
                    refusals: refusal_counts,
                    ..
                }) => {
                    ledger = Some(LedgerInfo {
                        active_grants: grants.len(),
                        reserved_ram_bytes,
                        reserved_cpu_cores,
                        reserved_storage_bytes,
                        grants: grants.iter().map(|g| grant_info(g, home)).collect(),
                    });
                    refusals = Some(
                        refusal_counts
                            .into_iter()
                            .map(|(k, v)| (redact_text(&k, home), v))
                            .collect(),
                    );
                }
                Ok(other) => {
                    missing.push(format!(
                        "ledger : réponse inattendue ({})",
                        reply_kind(&other)
                    ));
                }
                Err(e) => {
                    missing.push(format!("ledger : {}", redact_text(&e.to_string(), home)));
                }
            }
        }
        Err(e) => {
            daemon.error = Some(redact_text(&e.to_string(), home));
            missing.push("daemon : injoignable (aucun statut, ledger ni refus mesuré)".into());
        }
    }

    // Les refus restent utiles même si le ledger n'est pas pris en charge.
    // Une absence de capacité ne doit jamais devenir un ledger vide fictif.
    if ledger.is_none() && daemon.reachable {
        if let Ok(mut client) = DaemonClient::connect(socket) {
            if let Ok(Reply::Refusals { counts, .. }) = client.refusals() {
                refusals = Some(
                    counts
                        .into_iter()
                        .map(|(k, v)| (redact_text(&k, home), v))
                        .collect(),
                );
                missing.push("ledger : capacité absente — seuls les refus sont mesurés".into());
            }
        }
    }

    // --- fichiers locaux ---------------------------------------------------
    let node_state_path = dir.join("node-state.json");
    let node_state = read_node_state(&node_state_path, home);
    if node_state.is_none() {
        if node_state_path.exists() {
            missing.push("node-state : présent mais illisible (bail en cours ?)".into());
        } else {
            missing.push("node-state : absent (aucun bail en cours ou jamais démarré)".into());
        }
    }

    let config_info = read_config(home, &mut missing);

    let peers_path = dir.join("peers.json");
    let peers = match read_json(&peers_path) {
        Some(Value::Array(items)) => PeersInfo {
            present: true,
            count: Some(items.len()),
        },
        Some(Value::Object(map)) => PeersInfo {
            present: true,
            count: Some(map.len()),
        },
        Some(_) => PeersInfo {
            present: true,
            count: None,
        },
        None => PeersInfo {
            present: peers_path.exists(),
            count: None,
        },
    };

    let received = dir.join("received");
    let received_files = CountInfo {
        present: received.is_dir(),
        count: count_files(&received),
    };

    let mut files = Vec::new();
    for name in [
        "identity.json",
        "peers.json",
        "node-state.json",
        "pause.json",
        "ledger.json",
    ] {
        let p = dir.join(name);
        if p.exists() {
            files.push(FileInfo {
                name: name.to_string(),
                present: true,
                bytes: fs::metadata(&p).ok().map(|m| m.len()),
            });
        }
    }

    DiagnosticReport {
        schema: SCHEMA,
        generated_at: rfc3339_utc(now_unix()),
        client: ClientInfo {
            version: env!("CARGO_PKG_VERSION").to_string(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
        },
        daemon,
        status,
        ledger,
        refusals,
        local: LocalInfo {
            dir: redact_path(&dir, home),
            identity: identity_info,
            peers,
            received_files,
            node_state,
            config: config_info,
            files,
        },
        environment: env_entries(home),
        missing,
        redaction: RedactionInfo {
            applied: true,
            rules: vec![
                "chemin personnel → ~",
                "jetons de fournisseurs courants → <redacted>",
                "blocs PEM → <redacted>",
                "valeur d'environnement jamais recopiée (présence seule)",
                "identité : champs publics seuls (node_id, date, nombre de révocations)",
                "contenu du ledger : identifiants tronqués, aucun secret",
            ],
        },
        home: home.to_path_buf(),
    }
}

fn grant_info(g: &LedgerEntry, home: &Path) -> GrantInfo {
    GrantInfo {
        allocation_id: truncate_id(&redact_text(&g.allocation_id, home)),
        cpu_cores: g.cores,
        ram_bytes: g.ram_bytes,
        storage_bytes: g.storage_bytes,
        expires_at: g.expires_at.unwrap_or(0),
    }
}

fn capacity_info(c: Capacity) -> CapacityInfo {
    CapacityInfo {
        measured_bytes: c.measured,
        reservable_bytes: c.reservable,
        enforced_bytes: c.enforced,
        enforced_by_os: c.is_enforced(),
    }
}

#[derive(Deserialize)]
struct PublicIdentity {
    #[serde(default)]
    kem_pk_hex: String,
    #[serde(default)]
    sign_pk_hex: String,
    #[serde(default)]
    revoked_sign_pk_hex: Vec<String>,
    #[serde(default)]
    rotated_at_unix: Option<u64>,
}

fn read_identity(path: &Path) -> Option<PublicIdentity> {
    // Lecture en flux : les champs secrets inconnus sont ignorés par Serde et
    // ne sont jamais matérialisés dans une structure en mémoire.
    let file = File::open(path).ok()?;
    serde_json::from_reader::<_, PublicIdentity>(file).ok()
}

fn read_node_state(path: &Path, home: &Path) -> Option<NodeStateInfo> {
    let (state, age) = polygone_client::node::read_state(path).ok()?;
    Some(NodeStateInfo {
        status: state.status,
        age_secs: age.as_secs(),
        has_allocation: !state.allocation_id.is_empty(),
        served_blocks: state.served_blocks,
        served_bytes: state.served_bytes,
        connections_accepted: state.connections_accepted,
        connections_refused: state.connections_refused,
        stop_reason: state.stop_reason.map(|r| redact_text(&r, home)),
    })
}

/// Même règle que `polygoned` : `XDG_CONFIG_HOME` s'il existe, sinon `$HOME/.config`.
fn config_path_for(home: &Path) -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("polygone").join("daemon.toml");
    }
    home.join(".config").join("polygone").join("daemon.toml")
}

fn read_config(home: &Path, missing: &mut Vec<String>) -> ConfigInfo {
    let path = config_path_for(home);
    let Ok(text) = fs::read_to_string(&path) else {
        missing.push(format!("config : absente ({})", redact_path(&path, home)));
        return ConfigInfo {
            present: false,
            keys: Vec::new(),
            limits: BTreeMap::new(),
        };
    };
    let mut keys = Vec::new();
    let mut limits = BTreeMap::new();
    if let Ok(toml::Value::Table(table)) = toml::from_str::<toml::Value>(&text) {
        for (k, v) in table {
            // Un nom de clef secret n'entre pas dans le rapport, même sans valeur.
            if is_secret_key(&k) {
                continue;
            }
            keys.push(k.clone());
            // N'exporter que des scalaires numériques/booléens : aucune chaîne
            // libre ne peut porter un chemin ou un jeton.
            match v {
                toml::Value::Integer(n) => {
                    limits.insert(k, Value::from(n));
                }
                toml::Value::Float(n) => {
                    limits.insert(k, Value::from(n));
                }
                toml::Value::Boolean(b) => {
                    limits.insert(k, Value::from(b));
                }
                _ => {}
            }
        }
    }
    keys.sort();
    ConfigInfo {
        present: true,
        keys,
        limits,
    }
}

fn count_files(dir: &Path) -> Option<usize> {
    Some(
        fs::read_dir(dir)
            .ok()?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .count(),
    )
}

fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Variables `POLYGONE_*` : nom et présence, **valeur jamais lue**.
fn env_entries(_home: &Path) -> Vec<EnvInfo> {
    let mut out: Vec<EnvInfo> = std::env::vars_os()
        .filter_map(|(key, _)| {
            let name = key.into_string().ok()?;
            (name.starts_with("POLYGONE_") && !is_secret_key(&name))
                .then_some(EnvInfo { name, set: true })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub(super) fn truncate_id(id: &str) -> String {
    if id.chars().count() <= 12 {
        id.to_string()
    } else {
        let head: String = id.chars().take(12).collect();
        format!("{head}…")
    }
}

fn reply_kind(reply: &Reply) -> &'static str {
    match reply {
        Reply::Hello { .. } => "hello",
        Reply::Status { .. } => "status",
        Reply::Error { .. } => "error",
        Reply::Refusals { .. } => "refusals",
        Reply::Ledger { .. } => "ledger",
        Reply::Pong { .. } => "pong",
        _ => "autre",
    }
}

// ---------------------------------------------------------------------------
// Rendu, garde-fou, export
// ---------------------------------------------------------------------------
