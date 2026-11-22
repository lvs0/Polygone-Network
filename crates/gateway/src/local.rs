//! Données locales des domaines « Mon nœud » et « Réglages » (F1-API-01).
//!
//! Deux fichiers, deux lectures, aucune écriture : l'identité publique vient
//! de `~/.polygone/identity.json`, la configuration lecture seule de
//! `daemon.toml`. Les chemins sont injectables (`LocalPaths`) pour que chaque
//! route se teste sur des fichiers temporaires, jamais sur ceux de l'opérateur.
//!
//! Règle absolue : les clés SECRÈTES ne sont même pas désérialisées. La
//! structure `PublicIdentity` ne porte que des champs publics ; serde ignore
//! le reste du fichier. Un secret ne peut pas fuiter par un champ qu'on n'a
//! jamais lu.

use std::io::Write;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Value, json};

/// Chemins des données locales, résolus par défaut comme le client et le
/// daemon les résolent eux-mêmes (`HOME/.polygone`, `config_dir/polygone`,
/// `POLYGONE_DAEMON_SOCKET` prioritaire).
#[derive(Debug, Clone)]
pub struct LocalPaths {
    pub identity_file: PathBuf,
    pub config_file: PathBuf,
    pub daemon_socket: PathBuf,
}

impl Default for LocalPaths {
    fn default() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| home.join(".config"))
            .join("polygone");
        Self {
            identity_file: home.join(".polygone").join("identity.json"),
            config_file: config_dir.join("daemon.toml"),
            daemon_socket: polygoned::socket::socket_path(),
        }
    }
}

/// Ce qui peut mal tourner en lisant une donnée locale.
#[derive(Debug)]
pub enum LocalError {
    /// Le fichier n'existe pas.
    Absent,
    /// Le fichier existe mais n'est pas lisible/analysable.
    Unreadable(String),
    /// La configuration existe mais est invalide — jamais de repli silencieux
    /// sur des defaults : une config cassée doit se voir.
    ConfigInvalid(String),
    /// Le corps de modification est invalide : champ inconnu, palier inconnu,
    /// valeur hors bornes, plafonds incomplets.
    InvalidPatch(String),
    /// L'écriture atomique a échoué. Le fichier d'origine n'est pas modifié.
    WriteFailed(String),
}

/// Identité publique, seule partie du fichier d'identité qui sorte de la
/// machine. Les champs `*_sk_hex` du fichier ne sont PAS dans cette
/// structure : serde les ignore, ils n'entrent jamais en mémoire ici.
#[derive(Debug, Deserialize)]
pub struct PublicIdentity {
    pub pseudo: String,
    pub kem_pk_hex: String,
    pub sign_pk_hex: String,
    #[serde(default)]
    pub revoked_sign_pk_hex: Vec<String>,
    #[serde(default)]
    pub rotated_at_unix: Option<u64>,
}

/// Lit l'identité publique et dérive le `node_id` (ADR-0002 : BLAKE3 du
/// contexte et de la clé publique ML-DSA-65, même dérivation que le client).
///
/// `node_id` vaut `null` si la clé publique est illisible — un champ nul est
/// honnête, un identifiant inventé ne l'est pas.
pub fn read_public_identity(path: &std::path::Path) -> Result<Value, LocalError> {
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(LocalError::Absent),
        Err(e) => return Err(LocalError::Unreadable(e.to_string())),
    };
    let identity: PublicIdentity =
        serde_json::from_str(&raw).map_err(|e| LocalError::Unreadable(e.to_string()))?;
    let node_id = polygone_core::sign::node_id_from_sign_pk_hex(&identity.sign_pk_hex);
    Ok(json!({
        "pseudo": identity.pseudo,
        "node_id": node_id,
        "kem_pk_hex": identity.kem_pk_hex,
        "sign_pk_hex": identity.sign_pk_hex,
        "revoked_sign_pk_hex": identity.revoked_sign_pk_hex,
        "rotated_at_unix": identity.rotated_at_unix,
    }))
}

/// Configuration du daemon en lecture seule.
///
/// Fichier absent → defaults PRODUIT avec `source: "defaults"` (le daemon
/// ferait exactement ce choix au démarrage). Fichier présent mais invalide →
/// erreur explicite : masquer une config cassée derrière des defaults serait
/// un mensonge de plus.
pub fn read_settings(path: &std::path::Path) -> Result<Value, LocalError> {
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(settings_json(
                &polygoned::policy::glow_up::DaemonConfig::default(),
                "defaults",
                path,
            ));
        }
        Err(e) => return Err(LocalError::Unreadable(e.to_string())),
    };
    let config: polygoned::policy::glow_up::DaemonConfig =
        toml::from_str(&raw).map_err(|e| LocalError::ConfigInvalid(e.to_string()))?;
    Ok(settings_json(&config, "file", path))
}

/// Corps accepté par `POST /api/v1/settings`. Seuls le palier et les quatre
/// plafonds sont modifiables ; un champ inconnu est refusé plutôt qu'ignoré.
/// Les pourcentages sont lus en `u16` pour distinguer « hors bornes » d'un
/// JSON illisible.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsPatch {
    pub tier: Option<String>,
    pub max_cpu_percent: Option<u16>,
    pub max_ram_percent: Option<u16>,
    pub max_bandwidth_percent: Option<u16>,
    pub max_gpu_percent: Option<u16>,
}

const TIERS: [&str; 5] = ["eco", "balanced", "performance", "max", "custom"];

/// Modifie la configuration du daemon de façon bornée et durable.
///
/// # Ce que cette fonction garantit
///
/// - champs inconnus refusés (`deny_unknown_fields`) : l'API ne prétend pas
///   avoir appliqué ce qu'elle n'a pas compris ;
/// - palier parmi `eco`, `balanced`, `performance`, `max`, `custom` ;
/// - quatre plafonds fournis ensemble, chacun dans `0..=100` ;
/// - le reste du fichier (toggles, marges de sécurité, clés inconnues) est
///   conservé tel quel ;
/// - sauvegarde `daemon.toml.bak` avant remplacement, écriture temporaire,
///   `fsync`, permissions `0600`, puis `rename` atomique ;
/// - relecture par [`read_settings`] : la réponse est la configuration
///   effectivement relue, pas l'intention de l'appelant.
///
/// Le formatage TOML est normalisé (les commentaires du fichier sont perdus),
/// ce que la sauvegarde permet de retrouver.
pub fn write_settings(path: &std::path::Path, body: &[u8]) -> Result<Value, LocalError> {
    let patch: SettingsPatch = serde_json::from_slice(body)
        .map_err(|error| LocalError::InvalidPatch(format!("corps invalide : {error}")))?;

    let mut table = match std::fs::read_to_string(path) {
        Ok(raw) => raw
            .parse::<toml::Value>()
            .map_err(|error| LocalError::ConfigInvalid(error.to_string()))?
            .as_table()
            .cloned()
            .ok_or_else(|| LocalError::ConfigInvalid("racine TOML non-table".into()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => toml::value::Table::new(),
        Err(error) => return Err(LocalError::Unreadable(error.to_string())),
    };

    let provided = [
        patch.max_cpu_percent,
        patch.max_ram_percent,
        patch.max_bandwidth_percent,
        patch.max_gpu_percent,
    ];
    let provided_count = provided.iter().filter(|value| value.is_some()).count();
    if provided_count > 0 && provided_count < 4 {
        return Err(LocalError::InvalidPatch(
            "les quatre plafonds doivent être fournis ensemble".into(),
        ));
    }
    for (name, value) in [
        ("max_cpu_percent", patch.max_cpu_percent),
        ("max_ram_percent", patch.max_ram_percent),
        ("max_bandwidth_percent", patch.max_bandwidth_percent),
        ("max_gpu_percent", patch.max_gpu_percent),
    ] {
        if let Some(value) = value
            && value > 100
        {
            return Err(LocalError::InvalidPatch(format!(
                "{name} hors bornes : {value} (attendu 0..=100)"
            )));
        }
    }

    let requested_tier = match patch.tier.as_deref() {
        Some(raw) => {
            let normalized = raw.trim().to_ascii_lowercase();
            if !TIERS.contains(&normalized.as_str()) {
                return Err(LocalError::InvalidPatch(format!(
                    "palier inconnu : « {raw} » (attendu : {})",
                    TIERS.join(", ")
                )));
            }
            Some(normalized)
        }
        None => None,
    };
    if requested_tier.is_none() && provided_count == 0 {
        return Err(LocalError::InvalidPatch("aucun champ à modifier".into()));
    }
    if provided_count > 0
        && requested_tier
            .as_deref()
            .is_some_and(|tier| tier != "custom")
    {
        return Err(LocalError::InvalidPatch(
            "des plafonds personnalisés exigent le palier « custom »".into(),
        ));
    }

    let tier = match requested_tier {
        Some(tier) => tier,
        None if provided_count > 0 => "custom".to_string(),
        None => table
            .get("tier")
            .and_then(toml::Value::as_str)
            .map(|value| value.to_ascii_lowercase())
            .unwrap_or_else(|| "balanced".to_string()),
    };

    let has_existing_limits = table
        .get("custom_limits")
        .and_then(toml::Value::as_table)
        .is_some();
    if tier == "custom" && provided_count == 0 && !has_existing_limits {
        return Err(LocalError::InvalidPatch(
            "le palier « custom » exige les quatre plafonds".into(),
        ));
    }

    table.insert("tier".into(), toml::Value::String(tier.clone()));
    if provided_count == 4 {
        let mut limits = toml::value::Table::new();
        limits.insert(
            "max_cpu_percent".into(),
            toml::Value::Integer(i64::from(patch.max_cpu_percent.unwrap())),
        );
        limits.insert(
            "max_ram_percent".into(),
            toml::Value::Integer(i64::from(patch.max_ram_percent.unwrap())),
        );
        limits.insert(
            "max_bandwidth_percent".into(),
            toml::Value::Integer(i64::from(patch.max_bandwidth_percent.unwrap())),
        );
        limits.insert(
            "max_gpu_percent".into(),
            toml::Value::Integer(i64::from(patch.max_gpu_percent.unwrap())),
        );
        table.insert("custom_limits".into(), toml::Value::Table(limits));
    } else if tier != "custom" {
        // Changer de palier doit réellement changer les limites effectives :
        // garder un `custom_limits` hérité ferait mentir le palier affiché.
        table.remove("custom_limits");
    }

    let serialized = toml::to_string(&toml::Value::Table(table))
        .map_err(|error| LocalError::WriteFailed(format!("sérialisation TOML : {error}")))?;
    atomic_write(path, serialized.as_bytes())?;
    read_settings(path)
}

/// Écriture atomique : sauvegarde, fichier temporaire, `fsync`, permissions
/// `0600`, puis `rename`. Un lecteur ne voit jamais un TOML à moitié écrit.
fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> Result<(), LocalError> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| LocalError::WriteFailed("chemin sans dossier".into()))?;
    std::fs::create_dir_all(parent).map_err(|error| {
        LocalError::WriteFailed(format!("création de {} : {error}", parent.display()))
    })?;

    if path.exists() {
        let backup = path.with_extension("toml.bak");
        std::fs::copy(path, &backup).map_err(|error| {
            LocalError::WriteFailed(format!("sauvegarde {} : {error}", backup.display()))
        })?;
        restrict_permissions(&backup)?;
    }

    let temporary = path.with_extension("toml.tmp");
    {
        let mut file = std::fs::File::create(&temporary).map_err(|error| {
            LocalError::WriteFailed(format!("création de {} : {error}", temporary.display()))
        })?;
        file.write_all(bytes).map_err(|error| {
            LocalError::WriteFailed(format!("écriture de {} : {error}", temporary.display()))
        })?;
        file.sync_all().map_err(|error| {
            LocalError::WriteFailed(format!(
                "synchronisation de {} : {error}",
                temporary.display()
            ))
        })?;
    }
    restrict_permissions(&temporary)?;
    std::fs::rename(&temporary, path).map_err(|error| {
        let _ = std::fs::remove_file(&temporary);
        LocalError::WriteFailed(format!("remplacement de {} : {error}", path.display()))
    })?;
    if let Ok(directory) = std::fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

#[cfg(unix)]
fn restrict_permissions(path: &std::path::Path) -> Result<(), LocalError> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|error| {
        LocalError::WriteFailed(format!("permissions de {} : {error}", path.display()))
    })
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &std::path::Path) -> Result<(), LocalError> {
    Ok(())
}

/// Publie la configuration avec le MÊME vocabulaire que le fil daemon :
/// `tier` en minuscules (`balanced`, `performance`…), pas la forme PascalCase
/// de l'enum Rust. Une API qui parle deux langues pour la même valeur est
/// un piège à clients.
fn settings_json(
    config: &polygoned::policy::glow_up::DaemonConfig,
    source: &str,
    path: &std::path::Path,
) -> Value {
    let mut config_value = serde_json::to_value(config).unwrap_or_else(|_| json!({}));
    config_value["tier"] = json!(config.tier.as_str());
    json!({
        "config": config_value,
        "source": source,
        "path": path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "polygone-local-{}-{}-{}",
            tag,
            std::process::id(),
            crate::now_secs()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn identity_absente_est_une_erreur_absent() {
        let dir = temp_dir("absent");
        let err = read_public_identity(&dir.join("identity.json")).unwrap_err();
        assert!(matches!(err, LocalError::Absent));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn identity_publique_ne_contient_jamais_de_secret() {
        let dir = temp_dir("public");
        let path = dir.join("identity.json");
        // Fichier COMPLET tel que le client l'écrit, secrets inclus.
        std::fs::write(
            &path,
            r#"{
                "pseudo": "vox-test",
                "kem_pk_hex": "aa",
                "kem_sk_hex": "SECRET-KEM",
                "sign_pk_hex": "bb",
                "sign_sk_hex": "SECRET-SIGN",
                "revoked_sign_pk_hex": [],
                "rotated_at_unix": null
            }"#,
        )
        .unwrap();
        let value = read_public_identity(&path).unwrap();
        let text = value.to_string();
        assert!(!text.contains("SECRET-KEM"), "la clé secrète KEM a fuité");
        assert!(
            !text.contains("SECRET-SIGN"),
            "la clé secrète de signature a fuité"
        );
        assert!(!text.contains("sk_hex"), "un champ secret est publié");
        assert_eq!(value["pseudo"], "vox-test");
        // Clés publiques factices (« bb ») : la dérivation échoue proprement,
        // node_id est null — jamais un identifiant inventé.
        assert!(value["node_id"].is_null());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn identity_illisible_est_une_erreur_explicite() {
        let dir = temp_dir("broken");
        let path = dir.join("identity.json");
        std::fs::write(&path, "{ pas du json").unwrap();
        let err = read_public_identity(&path).unwrap_err();
        assert!(matches!(err, LocalError::Unreadable(_)));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn settings_absentes_rendent_les_defaults_produit() {
        let dir = temp_dir("defaults");
        let value = read_settings(&dir.join("daemon.toml")).unwrap();
        assert_eq!(value["source"], "defaults");
        assert_eq!(value["config"]["tier"], "balanced");
        assert_eq!(value["config"]["memory_limit_enabled"], true);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn settings_cassees_ne_sont_jamais_masquees() {
        let dir = temp_dir("badconfig");
        let path = dir.join("daemon.toml");
        std::fs::write(&path, "tier = \"n'importe quoi\"\n").unwrap();
        let err = read_settings(&path).unwrap_err();
        assert!(matches!(err, LocalError::ConfigInvalid(_)));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn settings_lues_depuis_le_fichier() {
        let dir = temp_dir("file");
        let path = dir.join("daemon.toml");
        std::fs::write(
            &path,
            "tier = \"performance\"\nmemory_limit_enabled = false\n",
        )
        .unwrap();
        let value = read_settings(&path).unwrap();
        assert_eq!(value["source"], "file");
        assert_eq!(value["config"]["tier"], "performance");
        assert_eq!(value["config"]["memory_limit_enabled"], false);
        // Les champs absents du fichier restent aux defaults produit.
        assert_eq!(value["config"]["bandwidth_shaping"], true);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn settings_write_is_atomic_backed_up_and_preserves_unrelated_keys() {
        let dir = temp_dir("write");
        let path = dir.join("daemon.toml");
        std::fs::write(&path, "tier = \"eco\"\nmemory_limit_enabled = false\n").unwrap();

        let value = write_settings(&path, br#"{"tier":"balanced"}"#).unwrap();
        assert_eq!(value["config"]["tier"], "balanced");
        assert_eq!(value["source"], "file");

        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(raw.contains("tier = \"balanced\""), "{raw}");
        assert!(
            raw.contains("memory_limit_enabled = false"),
            "un réglage non concerné a été perdu : {raw}"
        );
        let backup = std::fs::read_to_string(dir.join("daemon.toml.bak")).unwrap();
        assert!(backup.contains("tier = \"eco\""), "{backup}");
        assert!(
            !dir.join("daemon.toml.tmp").exists(),
            "fichier temporaire laissé"
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "la configuration doit rester privée");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn settings_write_requires_all_four_limits_for_custom() {
        let dir = temp_dir("limits");
        let path = dir.join("daemon.toml");

        let error = write_settings(&path, br#"{"max_cpu_percent":30}"#).unwrap_err();
        assert!(matches!(error, LocalError::InvalidPatch(_)));
        assert!(!path.exists(), "un refus ne doit rien écrire");

        let value = write_settings(
            &path,
            br#"{"max_cpu_percent":30,"max_ram_percent":40,"max_bandwidth_percent":50,"max_gpu_percent":0}"#,
        )
        .unwrap();
        assert_eq!(value["config"]["tier"], "custom");
        assert_eq!(value["config"]["custom_limits"]["max_ram_percent"], 40);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn settings_write_rejects_unknown_tier_out_of_range_and_empty_patch() {
        let dir = temp_dir("reject");
        let path = dir.join("daemon.toml");
        for body in [
            br#"{"tier":"turbo"}"#.as_slice(),
            br#"{"max_cpu_percent":150,"max_ram_percent":10,"max_bandwidth_percent":10,"max_gpu_percent":10}"#.as_slice(),
            br#"{"tier":"balanced","max_cpu_percent":10,"max_ram_percent":10,"max_bandwidth_percent":10,"max_gpu_percent":10}"#.as_slice(),
            br#"{}"#.as_slice(),
            br#"{"unknown":1}"#.as_slice(),
        ] {
            let error = write_settings(&path, body).unwrap_err();
            assert!(matches!(error, LocalError::InvalidPatch(_)));
        }
        assert!(!path.exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
