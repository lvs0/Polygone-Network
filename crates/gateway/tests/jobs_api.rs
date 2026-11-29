//! Preuve du plan de contrôle Compute à travers la couche de routage HTTP.
//!
//! Ces tests appellent [`Gateway::route`] directement : aucune route simulée,
//! aucun socket, mais le vrai parseur de corps, les vrais magasins et les vrais
//! codes d'erreur. Le parcours visé est celui du reset : créer un pool, y
//! ajouter un worker, soumettre un job, louer une tâche, l'acquitter, la
//! démarrer et la terminer.

use polygone_gateway::Gateway;
use polygone_gateway::http::{HttpRequest, HttpResponse};

fn temp_site(label: &str) -> std::path::PathBuf {
    let unique = format!(
        "polygone-jobs-api-{label}-{}-{}",
        std::process::id(),
        polygone_gateway::uuid_short()
    );
    let dir = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(&dir).expect("créer le site temporaire");
    dir
}

fn gateway() -> Gateway {
    Gateway::new(temp_site("site"))
}

fn get(target: &str) -> HttpRequest {
    HttpRequest::new("GET", target, Vec::new())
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

fn job_body(pool_id: &str) -> serde_json::Value {
    serde_json::json!({
        "pool_id": pool_id,
        "owner": "owner-node",
        "name": "sample batch",
        "workload_digest": "ab".repeat(32),
        "task_count": 1,
        "kind": "echo",
        "input_hex": hex::encode(b"hello"),
        "deadline_in_seconds": 600,
        "max_attempts": 1,
        "output_paths": ["out/result.txt"],
        "max_output_bytes": 65536
    })
}

#[tokio::test]
async fn pool_and_job_lifecycle_over_http() {
    let gateway = gateway();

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

    let member = gateway
        .route(post(
            &format!("/api/v1/pools/{pool_id}/members"),
            serde_json::json!({ "node_id": "node-a" }),
        ))
        .await;
    assert_eq!(member.status, 200);
    assert_eq!(body_json(&member)["pool"]["members"][0], "node-a");

    let submitted = gateway
        .route(post("/api/v1/jobs", job_body(&pool_id)))
        .await;
    assert_eq!(submitted.status, 201);
    let job = body_json(&submitted);
    let job_id = job["job"]["spec"]["id"]
        .as_str()
        .expect("id de job")
        .to_string();
    let task_id = job["job"]["task_states"]
        .as_object()
        .expect("états de tâches")
        .keys()
        .next()
        .expect("une tâche")
        .clone();
    assert_eq!(job["job"]["state"], "queued");

    let leased = gateway
        .route(post(
            &format!("/api/v1/jobs/{job_id}/lease"),
            serde_json::json!({ "worker": "node-a", "task_id": task_id, "ttl_seconds": 60 }),
        ))
        .await;
    assert_eq!(leased.status, 200);
    assert_eq!(body_json(&leased)["job"]["state"], "leased");

    let ack = gateway
        .route(post(
            &format!("/api/v1/jobs/{job_id}/ack"),
            serde_json::json!({ "worker": "node-a" }),
        ))
        .await;
    assert_eq!(ack.status, 200);
    assert_eq!(body_json(&ack)["job"]["state"], "accepted");

    let started = gateway
        .route(post(
            &format!("/api/v1/jobs/{job_id}/start"),
            serde_json::json!({}),
        ))
        .await;
    assert_eq!(started.status, 200);
    assert_eq!(body_json(&started)["job"]["state"], "running");

    let completed = gateway
        .route(post(
            &format!("/api/v1/jobs/{job_id}/complete"),
            serde_json::json!({ "task_id": task_id, "worker": "node-a" }),
        ))
        .await;
    assert_eq!(completed.status, 200);
    let final_job = body_json(&completed);
    assert_eq!(final_job["job"]["state"], "succeeded");
    assert_eq!(final_job["job"]["task_states"][&task_id], "succeeded");

    let fetched = gateway.route(get(&format!("/api/v1/jobs/{job_id}"))).await;
    assert_eq!(fetched.status, 200);
    assert_eq!(body_json(&fetched)["job"]["state"], "succeeded");
}

#[tokio::test]
async fn unknown_pool_is_a_404_not_a_phantom_job() {
    let gateway = gateway();
    let response = gateway
        .route(post("/api/v1/jobs", job_body("pool_missing")))
        .await;
    assert_eq!(response.status, 404);
    assert_eq!(body_json(&response)["error"], "job_not_found");
}

#[tokio::test]
async fn output_traversal_is_refused_before_any_state_is_written() {
    let gateway = gateway();
    let created = gateway
        .route(post(
            "/api/v1/pools",
            serde_json::json!({ "name": "lab", "owner": "owner-node" }),
        ))
        .await;
    let pool_id = body_json(&created)["pool"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mut body = job_body(&pool_id);
    body["output_paths"] = serde_json::json!(["../secret"]);
    let response = gateway.route(post("/api/v1/jobs", body)).await;
    assert_eq!(response.status, 400);
    assert_eq!(body_json(&response)["error"], "invalid_job_request");

    let listed = gateway.route(get("/api/v1/jobs")).await;
    assert_eq!(body_json(&listed)["jobs"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn a_second_concurrent_lease_is_refused() {
    let gateway = gateway();
    let created = gateway
        .route(post(
            "/api/v1/pools",
            serde_json::json!({ "name": "lab", "owner": "owner-node" }),
        ))
        .await;
    let pool_id = body_json(&created)["pool"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let submitted = gateway
        .route(post("/api/v1/jobs", job_body(&pool_id)))
        .await;
    let job = body_json(&submitted)["job"].clone();
    let job_id = job["spec"]["id"].as_str().unwrap().to_string();
    let task_id = job["task_states"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();

    let first = gateway
        .route(post(
            &format!("/api/v1/jobs/{job_id}/lease"),
            serde_json::json!({ "worker": "node-a", "task_id": task_id }),
        ))
        .await;
    assert_eq!(first.status, 200);

    let second = gateway
        .route(post(
            &format!("/api/v1/jobs/{job_id}/lease"),
            serde_json::json!({ "worker": "node-b", "task_id": task_id }),
        ))
        .await;
    assert_eq!(second.status, 409);
    assert_eq!(body_json(&second)["error"], "invalid_transition");
}

#[tokio::test]
async fn a_job_without_workload_digest_derives_it_from_the_input() {
    let gateway = gateway();
    let created = gateway
        .route(post(
            "/api/v1/pools",
            serde_json::json!({ "name": "lab", "owner": "owner-node" }),
        ))
        .await;
    let pool_id = body_json(&created)["pool"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mut body = job_body(&pool_id);
    body.as_object_mut().unwrap().remove("workload_digest");
    body["input_hex"] = serde_json::json!(hex::encode(b"polygone"));

    let response = gateway.route(post("/api/v1/jobs", body)).await;
    assert_eq!(response.status, 201);
    let job = body_json(&response);
    assert_eq!(
        job["job"]["spec"]["workload_digest"],
        blake3::hash(b"polygone").to_hex().to_string()
    );
}
