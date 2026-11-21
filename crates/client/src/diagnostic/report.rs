use super::model::*;
use super::redact::{redact_path, redact_text, walk};
use super::time::rfc3339_utc;
use anyhow::{bail, Context, Result};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

impl DiagnosticReport {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|e| format!("{{\"erreur\":\"{e}\"}}"))
    }

    /// Rendu humain : une ligne par fait mesuré, les trous nommés.
    pub fn render(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("Rapport de diagnostic — {}\n", self.generated_at));
        s.push_str(&format!("Schéma : {}\n\n", self.schema));

        s.push_str(&format!(
            "Client      : {} ({}-{})\n",
            self.client.version, self.client.os, self.client.arch
        ));
        match (&self.daemon.reachable, &self.daemon.version) {
            (true, Some(v)) => s.push_str(&format!(
                "Daemon      : joignable — {} · protocole {} · tier {}\n",
                v,
                self.daemon.protocol_version.unwrap_or(0),
                self.daemon.tier.as_deref().unwrap_or("?"),
            )),
            _ => s.push_str(&format!(
                "Daemon      : injoignable — {}\n",
                self.daemon.error.as_deref().unwrap_or("cause inconnue")
            )),
        }
        if self.daemon.reachable {
            s.push_str(&format!(
                "Capacités   : {}\n",
                if self.daemon.capabilities.is_empty() {
                    "(aucune annoncée)".to_string()
                } else {
                    self.daemon.capabilities.join(", ")
                }
            ));
        }

        if let Some(st) = &self.status {
            s.push_str(&format!(
                "Bail        : tier {}, seq {}, uptime {} s, rétrécissement {}\n",
                st.tier,
                st.seq,
                st.uptime_secs,
                if st.shrinking { "oui" } else { "non" }
            ));
            s.push_str(&format!(
                "Limites     : CPU {} % · RAM {} % · BW {} % · GPU {} %\n",
                st.max_cpu_percent,
                st.max_ram_percent,
                st.max_bandwidth_percent,
                st.max_gpu_percent
            ));
        } else {
            s.push_str("Bail        : non mesuré\n");
        }

        if let Some(l) = &self.ledger {
            s.push_str(&format!(
                "Ledger      : {} réservation(s) active(s), {} octets RAM, {} cœurs, {} octets stockage\n",
                l.active_grants, l.reserved_ram_bytes, l.reserved_cpu_cores, l.reserved_storage_bytes
            ));
        } else {
            s.push_str("Ledger      : non mesuré\n");
        }
        match &self.refusals {
            Some(counts) if counts.is_empty() => {
                s.push_str("Refus       : aucun depuis le démarrage\n");
            }
            Some(counts) => {
                let parts: Vec<String> = counts
                    .iter()
                    .map(|(k, v)| format!("{}={}", redact_text(k, &self.home), v))
                    .collect();
                s.push_str(&format!("Refus       : {}\n", parts.join(" · ")));
            }
            None => s.push_str("Refus       : non mesurés\n"),
        }

        let id = &self.local.identity;
        let rotation = match id.rotated_at_unix {
            Some(t) => format!("rotée le {}", rfc3339_utc(t)),
            None => "jamais rotée".to_string(),
        };
        s.push_str(&format!(
            "Identité    : {} · node_id {} · {}\n",
            if id.present { "présente" } else { "absente" },
            id.short_id.as_deref().unwrap_or("—"),
            rotation,
        ));
        let peers = self
            .local
            .peers
            .count
            .map(|count| count.to_string())
            .unwrap_or_else(|| "non mesurés".to_string());
        let received = self
            .local
            .received_files
            .count
            .map(|count| count.to_string())
            .unwrap_or_else(|| "non mesurés".to_string());
        s.push_str(&format!(
            "Pairs       : {} · fichiers reçus : {}\n",
            peers, received
        ));
        match &self.local.node_state {
            Some(ns) => s.push_str(&format!(
                "Nœud        : {} (il y a {} s) · {} blocs servis · {} connexions refusées\n",
                ns.status, ns.age_secs, ns.served_blocks, ns.connections_refused
            )),
            None => s.push_str("Nœud        : aucun état de bail\n"),
        }
        if self.local.config.present {
            s.push_str(&format!(
                "Config      : présente · {} clef(s) {}\n",
                self.local.config.keys.len(),
                if self.local.config.keys.is_empty() {
                    String::new()
                } else {
                    format!("({})", self.local.config.keys.join(", "))
                }
            ));
        } else {
            s.push_str("Config      : absente · non mesurée\n");
        }
        s.push_str(&format!("Répertoire  : {}\n", self.local.dir));

        let envs: Vec<String> = self
            .environment
            .iter()
            .map(|e| format!("{}={}", e.name, if e.set { "oui" } else { "non" }))
            .collect();
        if !envs.is_empty() {
            s.push_str(&format!("Env         : {}\n", envs.join(" · ")));
        }

        if !self.missing.is_empty() {
            s.push_str("\nNon mesuré :\n");
            for m in &self.missing {
                s.push_str(&format!("  - {m}\n"));
            }
        }
        s
    }

    /// Cherche des motifs de secret dans l'arbre sérialisé. Retourne des chemins
    /// de champs, **jamais les valeurs** — un rapport d'erreur ne doit pas fuir
    /// ce qu'il signale.
    pub fn lint(&self) -> Vec<String> {
        let value = match serde_json::to_value(self) {
            Ok(v) => v,
            Err(e) => return vec![format!("sérialisation impossible : {e}")],
        };
        let home_text = self.home.display().to_string();
        let node_id = value
            .pointer("/local/identity/node_id")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let mut found = Vec::new();
        walk(&value, "", &home_text, node_id.as_deref(), &mut found);
        found
    }

    /// Écrit le rapport. `None` ou `"-"` → stdout.
    pub fn export(&self, target: Option<&Path>) -> Result<()> {
        let issues = self.lint();
        if !issues.is_empty() {
            bail!(
                "rapport refusé : {} champ(s) suspect(s) — {}",
                issues.len(),
                issues.join(", ")
            );
        }
        let json = self.to_json();
        match target {
            None => {
                print!("{json}");
                Ok(())
            }
            Some(p) if p == Path::new("-") => {
                print!("{json}");
                Ok(())
            }
            Some(p) => {
                if let Some(parent) = p.parent() {
                    if !parent.as_os_str().is_empty() {
                        fs::create_dir_all(parent).with_context(|| {
                            format!("création du répertoire {}", parent.display())
                        })?;
                    }
                }
                write_private(p, json.as_bytes())?;
                eprintln!(
                    "diagnostic écrit : {} ({} octets, 0 secret détecté)",
                    redact_path(p, &self.home),
                    json.len()
                );
                Ok(())
            }
        }
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .context("destination sans nom de fichier")?;
    let mut temp_path = None;
    let mut file = None;

    for _ in 0..16 {
        let suffix = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".{}.{}.{}.tmp",
            name.to_string_lossy(),
            std::process::id(),
            suffix
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&candidate) {
            Ok(opened) => {
                temp_path = Some(candidate);
                file = Some(opened);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error).context("création du rapport privé"),
        }
    }

    let temp_path = temp_path.context("impossible de créer un fichier temporaire privé")?;
    let mut file = file.expect("temporary path and file are created together");
    let result = (|| -> Result<()> {
        file.write_all(bytes)
            .context("écriture du rapport temporaire")?;
        file.sync_all()
            .context("synchronisation du rapport temporaire")?;
        drop(file);
        fs::rename(&temp_path, path).context("publication atomique du rapport")?;
        #[cfg(unix)]
        if let Ok(directory) = fs::File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}
