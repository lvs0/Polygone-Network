//! Polygone Node — worker et CLI de jobs d'un pool privé.
//!
//! Deux usages, un seul binaire :
//!
//! - `worker` tourne sur la machine participante, interroge la gateway et
//!   exécute réellement les tâches avec ses propres ressources ;
//! - `submit` / `status` / `wait` / `result` sont le chemin demandeur : ils
//!   soumettent un job et rendent le résultat **avec son empreinte recalculée
//!   localement**, sans qu'il faille écrire du HTTP à la main.
//!
//! Aucune commande ne prétend à une garantie qu'elle n'applique pas : quand la
//! gateway ne répond pas ou refuse, le processus sort en 1 avec le motif.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use polygone_gateway::http_client::HttpClient;
use polygone_gateway::remote::RemoteWorker;

const USAGE: &str = "\
polygone-node — worker et client de jobs Compute

  polygone-node worker [--name NOM] [--once] [--interval-ms 500]
  polygone-node pool-create --name NOM --owner PROPRIETAIRE
  polygone-node pool-list
  polygone-node pool-add-member --pool ID --node NOM
  polygone-node submit --pool ID --kind blake3|echo --input TEXTE [--tasks N]
                       [--name NOM] [--max-output-bytes N]
  polygone-node status --job ID
  polygone-node wait   --job ID [--timeout S]
  polygone-node result --job ID

Options communes : --gateway http://HOTE:PORT   (ou POLYGONE_GATEWAY)
                   --token JETON               (ou POLYGONE_GATEWAY_TOKEN)
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `install.sh` vérifie chaque binaire installé avec `--version` ; refuser ce
    // drapeau ferait échouer la vérification post-installation.
    if args
        .first()
        .is_some_and(|arg| arg == "--version" || arg == "-V")
    {
        println!("polygone-node {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print!("{USAGE}");
        std::process::exit(if args.is_empty() { 2 } else { 0 });
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => fail(&format!("runtime tokio indisponible : {error}")),
    };
    if let Err(error) = runtime.block_on(run(&args)) {
        fail(&format!("{error:#}"));
    }
}

fn fail(message: &str) -> ! {
    eprintln!("polygone-node : {message}");
    std::process::exit(1);
}

async fn run(args: &[String]) -> Result<()> {
    let command = args[0].as_str();
    let rest = &args[1..];

    if command == "worker" {
        let gateway = gateway_url(rest)?;
        let token = token(rest);
        let identity = opt(rest, "--name").unwrap_or_else(|| "polygone-node".to_string());
        let worker = RemoteWorker::new(&gateway, token, identity.clone())?;
        println!(
            "worker « {identity} » → gateway {} (bail de 60 s, une tâche à la fois)",
            worker.gateway()
        );
        if flag(rest, "--once") {
            let executed = worker.step().await?;
            println!("une passe : {executed} tâche(s) exécutée(s)");
            return Ok(());
        }
        let interval = opt(rest, "--interval-ms")
            .map(|value| {
                value
                    .parse::<u64>()
                    .map(Duration::from_millis)
                    .context("--interval-ms doit être un entier de millisecondes")
            })
            .transpose()?
            .unwrap_or(Duration::from_millis(500));
        worker.run(interval).await;
        return Ok(());
    }

    // Toutes les commandes suivantes sont le côté demandeur.
    let client = HttpClient::new(&gateway_url(rest)?, token(rest))?;

    match command {
        "pool-create" => {
            let name = required(rest, "--name")?;
            let owner = required(rest, "--owner")?;
            let reply = client
                .post(
                    "/api/v1/pools",
                    &serde_json::json!({ "name": name, "owner": owner }),
                )
                .await?;
            let id = reply["pool"]["id"].as_str().unwrap_or_default().to_string();
            println!("pool créé : {id}");
            println!("propriétaire : {owner}");
            println!(
                "membres : {}",
                reply["pool"]["members"]
                    .as_array()
                    .map(|m| m.len())
                    .unwrap_or(0)
            );
            Ok(())
        }
        "pool-list" => {
            let reply = client.get("/api/v1/pools").await?;
            let pools = reply["pools"].as_array().cloned().unwrap_or_default();
            if pools.is_empty() {
                println!("aucun pool sur cette gateway");
                return Ok(());
            }
            for pool in pools {
                let members = pool["members"]
                    .as_array()
                    .map(|members| {
                        members
                            .iter()
                            .filter_map(serde_json::Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                println!(
                    "{}  {}  membres: [{}]",
                    pool["id"].as_str().unwrap_or("?"),
                    pool["name"].as_str().unwrap_or("?"),
                    members
                );
            }
            Ok(())
        }
        "pool-add-member" => {
            let pool = required(rest, "--pool")?;
            let node = required(rest, "--node")?;
            let reply = client
                .post(
                    &format!("/api/v1/pools/{pool}/members"),
                    &serde_json::json!({ "node_id": node }),
                )
                .await?;
            let members = reply["pool"]["members"]
                .as_array()
                .map(|members| members.len())
                .unwrap_or(0);
            println!("membre « {node} » enregistré dans {pool} ({members} membre(s))");
            Ok(())
        }
        "submit" => {
            let pool = required(rest, "--pool")?;
            let kind = required(rest, "--kind")?;
            if !matches!(kind.as_str(), "blake3" | "echo") {
                bail!("--kind doit être « blake3 » ou « echo » (reçu : {kind})");
            }
            let input = required(rest, "--input")?;
            let tasks = opt(rest, "--tasks")
                .map(|value| {
                    value
                        .parse::<usize>()
                        .context("--tasks doit être un entier")
                })
                .transpose()?
                .unwrap_or(1);
            let name = opt(rest, "--name").unwrap_or_else(|| format!("{kind} × {tasks}"));
            let owner = opt(rest, "--owner").unwrap_or_else(|| "cli".to_string());
            let max_output_bytes = opt(rest, "--max-output-bytes")
                .map(|value| {
                    value
                        .parse::<u64>()
                        .context("--max-output-bytes doit être un entier")
                })
                .transpose()?
                .unwrap_or(64 * 1024);
            // Le digest identifie la charge épinglée : c'est l'empreinte de
            // l'entrée réellement soumise, pas un identifiant décoratif.
            let digest = blake3::hash(input.as_bytes()).to_hex().to_string();
            let reply = client
                .post(
                    "/api/v1/jobs",
                    &serde_json::json!({
                        "pool_id": pool,
                        "owner": owner,
                        "name": name,
                        "workload_digest": digest,
                        "task_count": tasks,
                        "kind": kind,
                        "input_hex": hex::encode(input.as_bytes()),
                        "max_output_bytes": max_output_bytes,
                    }),
                )
                .await?;
            println!(
                "job soumis : {}",
                reply["job"]["spec"]["id"].as_str().unwrap_or("?")
            );
            println!(
                "  état        : {}",
                reply["job"]["state"].as_str().unwrap_or("?")
            );
            println!("  tâches      : {tasks}");
            println!("  charge      : blake3 {digest}");
            Ok(())
        }
        "status" => {
            let job_id = required(rest, "--job")?;
            let job = client.get(&format!("/api/v1/jobs/{job_id}")).await?;
            print_job(&job)?;
            Ok(())
        }
        "wait" => {
            let job_id = required(rest, "--job")?;
            let timeout = opt(rest, "--timeout")
                .map(|value| {
                    value
                        .parse::<u64>()
                        .context("--timeout doit être en secondes")
                })
                .transpose()?
                .unwrap_or(120);
            let deadline = Instant::now() + Duration::from_secs(timeout);
            loop {
                let job = client.get(&format!("/api/v1/jobs/{job_id}")).await?;
                let state = job["job"]["state"].as_str().unwrap_or("?").to_string();
                if matches!(
                    state.as_str(),
                    "succeeded" | "failed" | "cancelled" | "expired"
                ) {
                    print_job(&job)?;
                    if state != "succeeded" {
                        bail!("job terminé en « {state} »");
                    }
                    break;
                }
                if Instant::now() >= deadline {
                    bail!(
                        "job toujours « {state} » après {timeout} s — aucune perte silencieuse : l'état est lisible par `status`"
                    );
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            verify_results(&client, &job_id).await
        }
        "result" => {
            let job_id = required(rest, "--job")?;
            let job = client.get(&format!("/api/v1/jobs/{job_id}")).await?;
            print_job(&job)?;
            verify_results(&client, &job_id).await
        }
        other => {
            print!("{USAGE}");
            bail!("commande inconnue : {other}");
        }
    }
}

/// Affiche l'état réel d'un job, sans avancer ce qui n'est pas mesuré.
fn print_job(value: &serde_json::Value) -> Result<()> {
    let job = &value["job"];
    let id = job["spec"]["id"].as_str().unwrap_or("?");
    let state = job["state"].as_str().unwrap_or("?");
    println!("job {id}");
    println!("  état  : {state}");
    if let Some(error) = job["last_error"].as_str() {
        println!("  motif : {error}");
    }
    if let Some(states) = job["task_states"].as_object() {
        let mut entries: Vec<(&String, &serde_json::Value)> = states.iter().collect();
        entries.sort_by(|left, right| left.0.cmp(right.0));
        for (task_id, task_state) in entries {
            println!("  tâche {task_id} : {}", task_state.as_str().unwrap_or("?"));
        }
    }
    if let Some(attempts) = job["attempts"].as_array()
        && !attempts.is_empty()
    {
        println!("  tentatives : {}", attempts.len());
    }
    Ok(())
}

/// Lit les sorties et **recalcule** chaque empreinte localement.
///
/// C'est la vérification d'intégrité du demandeur : elle ne dépend pas de la
/// parole de la gateway ni de celle du worker.
async fn verify_results(client: &HttpClient, job_id: &str) -> Result<()> {
    let reply = client
        .get(&format!("/api/v1/jobs/{job_id}/results"))
        .await?;
    let results = reply["results"].as_array().cloned().unwrap_or_default();
    if results.is_empty() {
        bail!(
            "aucune sortie enregistrée pour {job_id} — un succès sans sortie n'est pas un résultat"
        );
    }
    let mut broken = 0usize;
    println!("sorties : {}", results.len());
    for result in &results {
        let task_id = result["task_id"].as_str().unwrap_or("?");
        let output_hex = result["output_hex"].as_str().unwrap_or_default();
        let claimed = result["blake3"].as_str().unwrap_or_default();
        let bytes = hex::decode(output_hex).context("sortie non hexadécimale")?;
        let recomputed = blake3::hash(&bytes).to_hex().to_string();
        let verdict = if recomputed == claimed {
            "intégrité vérifiée"
        } else {
            broken += 1;
            "INTÉGRITÉ ROMPUE"
        };
        println!(
            "  {task_id}  {} octets  blake3 {recomputed}  {verdict}",
            bytes.len()
        );
    }
    if broken > 0 {
        bail!("{broken} sortie(s) ne correspondent pas à leur empreinte");
    }
    println!(
        "OK — {} sortie(s), empreintes recalculées localement.",
        results.len()
    );
    Ok(())
}

fn gateway_url(args: &[String]) -> Result<String> {
    opt(args, "--gateway")
        .or_else(|| std::env::var("POLYGONE_GATEWAY").ok())
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!("--gateway requis (ou POLYGONE_GATEWAY), ex. http://127.0.0.1:8088")
        })
}

fn token(args: &[String]) -> Option<String> {
    opt(args, "--token").or_else(|| std::env::var("POLYGONE_GATEWAY_TOKEN").ok())
}

fn opt(args: &[String], name: &str) -> Option<String> {
    let index = args.iter().position(|arg| arg == name)?;
    args.get(index + 1).cloned()
}

fn required(args: &[String], name: &str) -> Result<String> {
    opt(args, name).ok_or_else(|| anyhow::anyhow!("{name} requis"))
}

fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|arg| arg == name)
}
