use super::collect::{build, truncate_id};
use super::model::*;
use super::redact::{redact_path, redact_text};
use super::time::{now_unix, rfc3339_utc};
use polygone_client::identity::LocalIdentity;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn temp_home(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "polygone-diag-{tag}-{}-{}",
        std::process::id(),
        now_unix()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".polygone")).unwrap();
    dir
}

#[test]
fn rfc3339_est_correct_sur_des_instants_connus() {
    assert_eq!(rfc3339_utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339_utc(1_700_000_000), "2023-11-14T22:13:20Z");
    assert_eq!(rfc3339_utc(951_782_400), "2000-02-29T00:00:00Z");
}

#[test]
fn chemins_personnels_sont_rendus_relatifs() {
    let home = Path::new("/home/lvs0");
    assert_eq!(
        redact_path(Path::new("/home/lvs0/.polygone/node-state.json"), home),
        "~/.polygone/node-state.json"
    );
    assert_eq!(redact_path(Path::new("/home/lvs0"), home), "~");
    assert_eq!(
        redact_path(Path::new("/etc/polygone"), home),
        "/etc/polygone"
    );
    assert_eq!(
        redact_path(Path::new("/home/lvs0-backup/fichier.json"), home),
        "/home/lvs0-backup/fichier.json"
    );
}

#[test]
fn jetons_evidents_sont_masques() {
    let home = Path::new("/home/lvs0");
    let out = redact_text(
        "échec sk-live-abcdefghijkl ghp_0123456789abcdef Bearer eyJhbGciOiJIUzI1NiJ9.payload",
        home,
    );
    assert!(!out.contains("sk-live"), "{out}");
    assert!(!out.contains("ghp_0123"), "{out}");
    assert!(!out.contains("eyJhbGci"), "{out}");
    assert!(out.contains("<redacted>"), "{out}");
}

#[test]
fn identite_absente_est_dite_absente_sans_inventer() {
    let home = temp_home("vide");
    let report = build(&home, &home.join(".polygone").join("absent.sock"));
    assert!(!report.local.identity.present);
    assert!(report.local.identity.node_id.is_none());
    assert!(!report.daemon.reachable);
    assert!(report.status.is_none());
    assert!(report.ledger.is_none());
    assert!(report
        .missing
        .iter()
        .any(|m| m.contains("identité : absente")));
    assert!(report
        .missing
        .iter()
        .any(|m| m.contains("daemon : injoignable")));
    assert!(report.missing.iter().any(|m| m.contains("node-state")));
    fs::remove_dir_all(&home).ok();
}

#[test]
fn aucun_secret_d_identite_ne_sort_et_le_node_id_est_calcule() {
    let home = temp_home("identite");
    let id = LocalIdentity::generate();
    let path = home.join(".polygone").join("identity.json");
    fs::write(&path, serde_json::to_string_pretty(&id).unwrap()).unwrap();

    let report = build(&home, &home.join(".polygone").join("absent.sock"));
    let json = report.to_json();

    assert!(report.local.identity.present);
    let expected = polygone_core::sign::node_id_from_sign_pk_hex(&id.sign_pk_hex);
    assert_eq!(report.local.identity.node_id, expected);
    assert!(
        !json.contains(&id.kem_sk_hex),
        "clef KEM secrète dans le rapport"
    );
    assert!(
        !json.contains(&id.sign_sk_hex),
        "clef de signature secrète dans le rapport"
    );
    assert!(
        !json.contains(&home.display().to_string()),
        "HOME absolu dans le rapport"
    );
    assert_eq!(report.local.dir, "~/.polygone");
    assert!(report.lint().is_empty(), "{:?}", report.lint());

    fs::remove_dir_all(&home).ok();
}

#[test]
fn le_garde_refuse_un_rapport_qui_contient_une_clef() {
    let home = temp_home("garde");
    let mut report = build(&home, &home.join(".polygone").join("absent.sock"));
    // Régression simulée : un champ libre reçoit la clef secrète.
    report.daemon.error = Some("61".repeat(32));
    let issues = report.lint();
    assert!(!issues.is_empty());
    assert!(
        issues.iter().any(|i| i.contains("daemon.error")),
        "{issues:?}"
    );

    let target = home.join("rapport.json");
    let err = report.export(Some(&target)).unwrap_err().to_string();
    assert!(err.contains("rapport refusé"), "{err}");
    assert!(
        !target.exists(),
        "un rapport suspect ne doit pas être écrit"
    );

    fs::remove_dir_all(&home).ok();
}

#[test]
fn le_garde_refuse_un_jeton_dans_un_nom_de_clef() {
    let home = temp_home("clef");
    let mut report = build(&home, &home.join(".polygone").join("absent.sock"));
    report
        .local
        .config
        .limits
        .insert("api_key".into(), Value::from("valeur"));
    assert!(report.lint().iter().any(|i| i.contains("clef interdite")));
    fs::remove_dir_all(&home).ok();
}

#[test]
fn environnement_ne_divulgue_que_la_presence() {
    let home = temp_home("env");
    let report = build(&home, &home.join(".polygone").join("absent.sock"));
    let json = report.to_json();
    for var in std::env::vars().filter(|(k, _)| k.starts_with("POLYGONE_")) {
        assert!(
            !json.contains(&var.1),
            "valeur de {} exposée dans le rapport",
            var.0
        );
    }
    for e in &report.environment {
        assert!(e.set);
    }
    fs::remove_dir_all(&home).ok();
}

#[test]
fn un_rapport_propre_s_ecrit_et_se_relit() {
    let home = temp_home("ecriture");
    let report = build(&home, &home.join(".polygone").join("absent.sock"));
    let target = home.join("diag").join("rapport.json");
    report.export(Some(&target)).unwrap();
    let text = fs::read_to_string(&target).unwrap();
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["schema"], SCHEMA);
    assert_eq!(parsed["daemon"]["reachable"], false);
    assert!(parsed["missing"].is_array());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "le rapport doit être privé");
    }
    fs::remove_dir_all(&home).ok();
}

#[test]
fn node_state_frais_est_lu_et_son_age_donne() {
    let home = temp_home("etat");
    let dir = home.join(".polygone");
    let now = now_unix();
    let mut f = fs::File::create(dir.join("node-state.json")).unwrap();
    let json = r#"{"pid":1,"started_at_unix":START,"updated_at_unix":END,"status":"serving",
                 "allocation_id":"a","ram_gb":1.0,"cpu_cores":2,"listen":"127.0.0.1:0",
                 "max_transfers":4,"served_blocks":7,"served_bytes":1024,
                 "connections_accepted":3,"connections_refused":1}"#
        .replace("START", &(now - 60).to_string())
        .replace("END", &(now - 5).to_string());
    f.write_all(json.as_bytes()).unwrap();
    let report = build(&home, &dir.join("absent.sock"));
    let st = report.local.node_state.expect("node-state lu");
    assert_eq!(st.status, "serving");
    assert!(st.has_allocation);
    assert_eq!(st.served_blocks, 7);
    assert!(st.age_secs >= 5 && st.age_secs < 10, "âge {}", st.age_secs);
    fs::remove_dir_all(&home).ok();
}

#[test]
fn ledger_et_refus_sont_tronques_et_tries() {
    let ledger = LedgerInfo {
        active_grants: 1,
        reserved_ram_bytes: 1024,
        reserved_cpu_cores: 2,
        reserved_storage_bytes: 0,
        grants: vec![GrantInfo {
            allocation_id: truncate_id("0123456789abcdef0123456789abcdef"),
            cpu_cores: 2,
            ram_bytes: 1024,
            storage_bytes: 0,
            expires_at: 1,
        }],
    };
    let mut refusals = BTreeMap::new();
    refusals.insert("ram_insuffisante".to_string(), 3);
    refusals.insert("cpu_insuffisant".to_string(), 1);
    let keys: Vec<_> = refusals.keys().cloned().collect();
    assert_eq!(keys, vec!["cpu_insuffisant", "ram_insuffisante"]);
    assert_eq!(ledger.grants[0].allocation_id, "0123456789ab…");
}

#[test]
fn bearer_token_embedded_in_header_is_redacted_and_lint_detects_it() {
    let home = Path::new("/home/lvs0");
    let credential = "token-bearer-ultra-confidentiel-123";
    let input = format!("Authorization: Bearer {credential}");
    let redacted = redact_text(&input, home);
    assert!(!redacted.contains(credential), "{redacted}");

    let mut report = build(
        Path::new("/tmp/diag-test-home"),
        Path::new("/tmp/missing.sock"),
    );
    report.daemon.error = Some(input);
    assert!(report.lint().iter().any(|issue| issue.contains("bearer")));
}

#[test]
fn node_state_stop_reason_redacts_home_path() {
    let home = temp_home("stop-reason");
    let dir = home.join(".polygone");
    let now = now_unix();
    let content = format!(
        r#"{{"pid":1,"started_at_unix":{},"updated_at_unix":{},"status":"stopped","allocation_id":"a","ram_gb":1.0,"cpu_cores":1,"listen":"127.0.0.1:0","max_transfers":1,"served_blocks":0,"served_bytes":0,"connections_accepted":0,"connections_refused":0,"stop_reason":"fichier {}","released":true}}"#,
        now.saturating_sub(10),
        now,
        home.display()
    );
    fs::write(dir.join("node-state.json"), content).unwrap();
    let report = build(&home, &dir.join("absent.sock"));
    let json = report.to_json();
    assert!(!json.contains(&home.display().to_string()), "{json}");
    assert!(report.lint().is_empty(), "{:?}", report.lint());
    fs::remove_dir_all(&home).ok();
}

#[test]
fn refus_without_ledger_never_become_zero_reservations() {
    let home = temp_home("refus-only");
    let mut report = build(&home, &home.join(".polygone/absent.sock"));
    report.ledger = None;
    report.refusals = Some(BTreeMap::from([("policy".to_string(), 2)]));
    let json: Value = serde_json::from_str(&report.to_json()).unwrap();
    assert!(json["ledger"].is_null());
    assert_eq!(json["refusals"]["policy"], 2);
    let rendered = report.render();
    assert!(rendered.contains("Ledger      : non mesuré"));
    assert!(rendered.contains("policy=2"));
    assert!(!rendered.contains("0 réservation"));
    fs::remove_dir_all(&home).ok();
}

#[cfg(unix)]
#[test]
fn reexport_prive_remplace_aussi_les_permissions_existantes() {
    use std::os::unix::fs::PermissionsExt;
    let home = temp_home("permissions");
    let report = build(&home, &home.join(".polygone/absent.sock"));
    let target = home.join("diagnostic.json");
    fs::write(&target, "ancien").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).unwrap();
    report.export(Some(&target)).unwrap();
    let mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    assert!(serde_json::from_slice::<Value>(&fs::read(&target).unwrap()).is_ok());
    fs::remove_dir_all(&home).ok();
}

#[test]
fn bearer_and_secret_field_names_are_case_insensitive() {
    let home = Path::new("/home/lvs0");
    for input in [
        "Authorization:Bearer secret-value",
        "authorization:bearer secret-value",
        "Bearer:secret-value",
    ] {
        let redacted = redact_text(input, home);
        assert!(!redacted.contains("secret-value"), "{redacted}");
    }
    for field in [
        "accessToken",
        "private_key_hex",
        "signing_secret",
        "kemSecret",
        "refresh_token",
    ] {
        assert!(super::redact::is_secret_key(field), "{field}");
    }
}
