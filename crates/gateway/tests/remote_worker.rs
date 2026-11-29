//! Porte A du reset, volet technique : une soumission est exécutée par un
//! worker **hors** du processus de la gateway, et la sortie revient avec une
//! empreinte que la gateway recalcule.
//!
//! Ce que ces tests prouvent : le transport authentifié fonctionne, un worker
//! distinct prend le bail, exécute, et sa sortie est acceptée seulement si
//! l'empreinte recalculée correspond. Ce qu'ils ne prouvent pas : deux hôtes
//! physiques (voir `docs/proofs/`).

use std::time::Duration;

use polygone_gateway::http_client::HttpClient;
use polygone_gateway::remote::RemoteWorker;
use polygone_gateway::{Gateway, ServeOptions};
use tokio::net::TcpListener;

const TOKEN: &str = "jeton-de-test-0123456789abcdef0123456789abcdef";

fn temp_site(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "polygone-remote-{label}-{}-{}",
        std::process::id(),
        polygone_gateway::uuid_short()
    ));
    std::fs::create_dir_all(&dir).expect("créer le site temporaire");
    dir
}

/// Démarre une gateway réelle sur une socket TCP, sans worker local : le seul
/// worker de ces tests est celui qu'on lance explicitement.
async fn start_gateway() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("lier");
    let address = listener.local_addr().expect("adresse locale");
    let site = temp_site("site");
    tokio::spawn(async move {
        // Aucun fichier : chaque test a sa propre gateway en mémoire, et aucun
        // worker local ne vient voler le bail du worker distant.
        Gateway::serve_with_options(
            listener,
            site,
            ServeOptions {
                api_token: Some(TOKEN.to_string()),
                ..ServeOptions::default()
            },
        )
        .await
        .expect("servir");
    });
    let base = format!("http://{address}");
    let probe = HttpClient::new(&base, Some(TOKEN.to_string())).expect("client");
    for _ in 0..200 {
        if probe.get("/api/v1/pools").await.is_ok() {
            return base;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("la gateway n'a pas répondu en 4 s");
}

async fn create_pool(client: &HttpClient) -> String {
    let reply = client
        .post(
            "/api/v1/pools",
            &serde_json::json!({ "name": "lab", "owner": "hope" }),
        )
        .await
        .expect("pool créé");
    reply["pool"]["id"]
        .as_str()
        .expect("identifiant de pool")
        .to_string()
}

async fn submit(client: &HttpClient, pool_id: &str, tasks: usize) -> String {
    let reply = client
        .post(
            "/api/v1/jobs",
            &serde_json::json!({
                "pool_id": pool_id,
                "owner": "hope",
                "name": "blake3 batch",
                "workload_digest": "cd".repeat(32),
                "task_count": tasks,
                "kind": "blake3",
                "input_hex": hex::encode(b"polygone"),
                "max_output_bytes": 65536
            }),
        )
        .await
        .expect("job soumis");
    reply["job"]["spec"]["id"]
        .as_str()
        .expect("identifiant de job")
        .to_string()
}

async fn job_state(client: &HttpClient, job_id: &str) -> String {
    let reply = client
        .get(&format!("/api/v1/jobs/{job_id}"))
        .await
        .expect("job lisible");
    reply["job"]["state"].as_str().unwrap_or("?").to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_remote_worker_executes_a_job_and_the_gateway_keeps_the_verified_output() {
    let base = start_gateway().await;
    let client = HttpClient::new(&base, Some(TOKEN.to_string())).expect("client");
    let pool_id = create_pool(&client).await;
    let job_id = submit(&client, &pool_id, 2).await;

    let worker = RemoteWorker::new(&base, Some(TOKEN.to_string()), "cue-sandbox").expect("worker");
    let mut state = String::new();
    for _ in 0..20 {
        worker.step().await.expect("une passe de worker");
        state = job_state(&client, &job_id).await;
        if state == "succeeded" {
            break;
        }
    }

    assert_eq!(
        state, "succeeded",
        "le job doit aboutir par le worker distant"
    );

    let job = client
        .get(&format!("/api/v1/jobs/{job_id}"))
        .await
        .expect("job");
    assert!(
        serde_json::to_string(&job)
            .expect("job sérialisable")
            .contains("cue-sandbox"),
        "l'historique doit nommer le worker qui a exécuté, pas la gateway"
    );

    let results = client
        .get(&format!("/api/v1/jobs/{job_id}/results"))
        .await
        .expect("sorties");
    let entries = results["results"].as_array().expect("liste de sorties");
    assert_eq!(entries.len(), 2, "une sortie par tâche");
    let expected = blake3::hash(b"polygone").to_hex().to_string();
    let expected_digest = blake3::hash(expected.as_bytes()).to_hex().to_string();
    for entry in entries {
        assert_eq!(
            entry["output_hex"].as_str().expect("hexadécimal"),
            hex::encode(expected.as_bytes()),
            "la sortie EST l'empreinte BLAKE3 de l'entrée"
        );
        assert_eq!(entry["blake3"].as_str(), Some(expected_digest.as_str()));
        assert_eq!(entry["output_len"].as_u64(), Some(expected.len() as u64));
        assert_eq!(entry["kind"].as_str(), Some("blake3"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_checksum_that_does_not_match_the_received_bytes_is_refused() {
    let base = start_gateway().await;
    let client = HttpClient::new(&base, Some(TOKEN.to_string())).expect("client");
    let pool_id = create_pool(&client).await;
    let job_id = submit(&client, &pool_id, 1).await;

    let job = client
        .get(&format!("/api/v1/jobs/{job_id}"))
        .await
        .expect("job");
    let task_id = job["job"]["task_states"]
        .as_object()
        .and_then(|states| states.keys().next().cloned())
        .expect("une tâche");

    client
        .post(
            &format!("/api/v1/jobs/{job_id}/lease"),
            &serde_json::json!({ "worker": "cue-sandbox", "task_id": task_id, "ttl_seconds": 60 }),
        )
        .await
        .expect("bail");
    client
        .post(
            &format!("/api/v1/jobs/{job_id}/ack"),
            &serde_json::json!({ "worker": "cue-sandbox" }),
        )
        .await
        .expect("acquittement");
    client
        .post(
            &format!("/api/v1/jobs/{job_id}/start"),
            &serde_json::json!({}),
        )
        .await
        .expect("démarrage");

    // Octets réels, empreinte d'un autre contenu : la gateway doit recalculer.
    let body = serde_json::json!({
        "task_id": task_id,
        "worker": "cue-sandbox",
        "output_hex": hex::encode(b"polygone"),
        "blake3": blake3::hash(b"autre chose").to_hex().to_string(),
        "output_len": 8
    });
    let encoded = serde_json::to_vec(&body).expect("corps");
    let reply = client
        .request(
            "POST",
            &format!("/api/v1/jobs/{job_id}/complete"),
            Some(&encoded),
        )
        .await
        .expect("réponse");
    assert_eq!(reply.status, 400, "une empreinte fausse est un refus");
    let error = reply.json().expect("JSON d'erreur");
    assert_eq!(error["error"], "integrity_mismatch");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or_default()
            .contains("recalculée"),
        "le refus doit nommer l'écart, pas rester muet : {error}"
    );
    assert_ne!(
        job_state(&client, &job_id).await,
        "succeeded",
        "une sortie refusée ne doit jamais produire un succès"
    );

    // Même requête avec l'empreinte réelle : le succès, et lui seul, passe.
    let honest = serde_json::json!({
        "task_id": task_id,
        "worker": "cue-sandbox",
        "output_hex": hex::encode(b"polygone"),
        "blake3": blake3::hash(b"polygone").to_hex().to_string(),
        "output_len": 8
    });
    client
        .post(&format!("/api/v1/jobs/{job_id}/complete"), &honest)
        .await
        .expect("succès accepté");
    assert_eq!(job_state(&client, &job_id).await, "succeeded");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_api_refuses_a_client_without_the_bearer_token() {
    let base = start_gateway().await;
    let anonymous = HttpClient::new(&base, None).expect("client sans jeton");
    let reply = anonymous
        .request("GET", "/api/v1/pools", None)
        .await
        .expect("réponse");
    assert_eq!(reply.status, 401, "sans jeton, l'API ne répond pas");
    assert_eq!(reply.json().expect("JSON")["error"], "api_token_required");

    let authenticated = HttpClient::new(&base, Some(TOKEN.to_string())).expect("client");
    authenticated
        .get("/api/v1/pools")
        .await
        .expect("avec jeton, l'API répond");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wrong_token_is_refused_like_no_token_at_all() {
    let base = start_gateway().await;
    let wrong = HttpClient::new(
        &base,
        Some("mauvais-jeton-0123456789abcdef0123456789abcdef".to_string()),
    )
    .expect("client");
    let reply = wrong
        .request("GET", "/api/v1/pools", None)
        .await
        .expect("réponse");
    assert_eq!(reply.status, 401);
}
