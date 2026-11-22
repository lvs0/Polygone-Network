//! Preuve que la boucle Compute va jusqu'au résultat.
//!
//! Sans ce test, `POST /api/v1/jobs` rendait un job `queued` que personne
//! n'exécutait. Ici le worker local réel prend le bail, exécute la tâche,
//! enregistre la sortie et la gateway lit cette sortie par sa route.

use polygone_gateway::Gateway;
use polygone_gateway::http::{HttpRequest, HttpResponse};
use polygone_gateway::worker::LocalWorker;

fn temp_site(label: &str) -> std::path::PathBuf {
    let unique = format!(
        "polygone-jobs-worker-{label}-{}-{}",
        std::process::id(),
        polygone_gateway::uuid_short()
    );
    let dir = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(&dir).expect("créer le site temporaire");
    dir
}

fn post(target: &str, body: serde_json::Value) -> HttpRequest {
    HttpRequest::new(
        "POST",
        target,
        serde_json::to_vec(&body).expect("sérialiser"),
    )
}

fn body_json(response: &HttpResponse) -> serde_json::Value {
    serde_json::from_slice(&response.body).expect("réponse JSON")
}

#[tokio::test]
async fn a_submitted_job_is_executed_and_its_output_is_readable() {
    let gateway = Gateway::new(temp_site("site"));

    let created = gateway
        .route(post(
            "/api/v1/pools",
            serde_json::json!({ "name": "lab", "owner": "owner-node" }),
        ))
        .await;
    assert_eq!(created.status, 201);
    let pool_id = body_json(&created)["pool"]["id"]
        .as_str()
        .expect("id de pool")
        .to_string();

    let submitted = gateway
        .route(post(
            "/api/v1/jobs",
            serde_json::json!({
                "pool_id": pool_id,
                "owner": "owner-node",
                "name": "two blake3 tasks",
                "workload_digest": "cd".repeat(32),
                "task_count": 2,
                "kind": "blake3",
                "input_hex": hex::encode(b"hello"),
                "deadline_in_seconds": 600,
                "max_attempts": 1,
                "output_paths": ["out/result.txt"],
                "max_output_bytes": 65536
            }),
        ))
        .await;
    assert_eq!(submitted.status, 201);
    let job = body_json(&submitted);
    let job_id = job["job"]["spec"]["id"]
        .as_str()
        .expect("id de job")
        .to_string();
    assert_eq!(job["job"]["state"], "queued");

    let worker = LocalWorker::new(gateway.jobs.clone(), "test-worker");
    let mut steps = 0;
    loop {
        worker.step().await;
        steps += 1;
        let job = gateway
            .route(HttpRequest::new(
                "GET",
                format!("/api/v1/jobs/{job_id}"),
                Vec::new(),
            ))
            .await;
        assert_eq!(job.status, 200);
        if body_json(&job)["job"]["state"] == "succeeded" {
            break;
        }
        assert!(steps < 20, "le job n'a pas abouti en 20 passes");
    }

    let results = gateway
        .route(HttpRequest::new(
            "GET",
            format!("/api/v1/jobs/{job_id}/results"),
            Vec::new(),
        ))
        .await;
    assert_eq!(results.status, 200);
    let results = body_json(&results);
    let entries = results["results"].as_array().expect("liste de sorties");
    assert_eq!(entries.len(), 2, "une sortie par tâche");
    // `blake3` rend l'empreinte de l'entrée sous forme hexadécimale : la
    // sortie de la tâche est donc ces octets ASCII, et `blake3` (le champ)
    // empreinte la sortie elle-même pour l'intégrité du transport.
    let expected = blake3::hash(b"hello").to_hex().to_string();
    let output_digest = blake3::hash(expected.as_bytes()).to_hex().to_string();
    for entry in entries {
        assert_eq!(entry["kind"], "blake3");
        assert_eq!(
            hex::decode(entry["output_hex"].as_str().expect("hexadécimal"))
                .expect("hexadécimal valide"),
            expected.as_bytes().to_vec(),
            "la sortie EST l'empreinte BLAKE3 de l'entrée"
        );
        assert_eq!(entry["blake3"], output_digest);
        assert_eq!(entry["output_len"], expected.len());
    }
}

#[tokio::test]
async fn results_are_not_invented_for_an_unknown_job() {
    let gateway = Gateway::new(temp_site("unknown"));
    let response = gateway
        .route(HttpRequest::new(
            "GET",
            "/api/v1/jobs/job_inexistant/results",
            Vec::new(),
        ))
        .await;
    assert_eq!(response.status, 404);
}
