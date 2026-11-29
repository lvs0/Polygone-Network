//! Routage pur : entrée [`HttpRequest`], sortie [`HttpResponse`].
//!
//! Rien ici n'ouvre de socket, ce qui permet de tester chaque route en
//! mémoire. La couche réseau de `lib.rs` ne fait que lire puis écrire.

use polygone_core::task::{TaskId, TaskState};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::http::{HttpRequest, HttpResponse};
use crate::jobs::{
    AddMemberRequest, CreateJobRequest, CreatePoolRequest, FailRequest, JobStoreError,
    LeaseRequest, TaskRequest, WorkerRequest,
};
use crate::static_files;
use crate::tasks::{CreateTaskRequest, DEFAULT_TASK_LIST_LIMIT, MAX_TASK_LIST_LIMIT, StoreError};
use crate::{
    Gateway, MAX_PENDING_PAIRINGS, NodeInfo, PAIR_TOKEN_TTL_SECS, PairAcceptRequest, PairRequest,
    PairToken, PendingPing, now_secs, uuid_short,
};

/// État déclaré d'un service. C'est une affirmation sur le code, pas un
/// objectif : `partial` veut dire qu'une partie manque, et le commentaire de la
/// table dit laquelle.
#[derive(Clone, Copy, Serialize)]
pub struct ServiceStatus {
    pub name: &'static str,
    pub state: &'static str,
    /// Version depuis laquelle cet état est vrai.
    pub since: &'static str,
}

/// Table des services, alignée sur `STAGING.md`.
///
/// - `msg`, `drive`, `hide` : livrés et testés dans le binaire `polygone` ;
/// - `petals` : inférence locale livrée (Ollama), plan de pipeline distribué
///   présent, inférence distribuée **non** branchée ;
/// - `serverless` : crate et CLI présents (quorum + Shamir de transit),
///   dispatch réel sur le relay **non** branché.
pub const SERVICES: &[ServiceStatus] = &[
    ServiceStatus {
        name: "msg",
        state: "live",
        since: "2.0.0",
    },
    ServiceStatus {
        name: "drive",
        state: "live",
        since: "2.0.0",
    },
    ServiceStatus {
        name: "hide",
        state: "live",
        since: "2.0.0",
    },
    ServiceStatus {
        name: "petals",
        state: "partial",
        since: "2.1.0-dev",
    },
    ServiceStatus {
        name: "serverless",
        state: "partial",
        since: "2.1.0-dev",
    },
];

/// Fenêtre anti-rejeu d'un heartbeat : ±5 minutes, comme les sessions.
pub const HEARTBEAT_WINDOW_SECS: u64 = 300;

/// Message canonique signé par le nœud. On signe ce triplet, pas le JSON :
/// une resérialisation différente ne change pas la signature.
pub fn heartbeat_message(node_id: &str, timestamp: u64) -> String {
    format!("polygone-heartbeat-v1\n{node_id}\n{timestamp}")
}

/// Heartbeat poussé par le nœud. La clé publique n'est **pas** dans le corps :
/// elle est celle épinglée à l'appairage, donc un heartbeat ne peut pas
/// substituer une autre identité.
#[derive(Debug, Deserialize)]
pub struct HeartbeatRequest {
    pub node_id: String,
    pub timestamp: u64,
    pub signature_hex: String,
}

/// Durée de vie d'un challenge de ping : au-delà, la mesure est périmée.
pub const PING_TTL_SECS: u64 = 30;
/// Plafond de RTT accepté : au-delà, la mesure n'est pas crédible pour un pair.
pub const MAX_RTT_MS: u64 = 60_000;

/// Message signé pour demander un challenge de mesure.
pub fn ping_message(node_id: &str, timestamp: u64) -> String {
    format!("polygone-ping-v1\n{node_id}\n{timestamp}")
}

/// Message signé qui rapporte un RTT mesuré. Le challenge et la valeur sont
/// dans la signature : un pong ne peut pas être rejoué pour une autre mesure.
pub fn pong_message(node_id: &str, timestamp: u64, challenge: &str, rtt_ms: u64) -> String {
    format!("polygone-pong-v1\n{node_id}\n{timestamp}\n{challenge}\n{rtt_ms}")
}

#[derive(Debug, Deserialize)]
pub struct PongRequest {
    pub node_id: String,
    pub timestamp: u64,
    pub challenge: String,
    pub rtt_ms: u64,
    pub signature_hex: String,
}

fn valid_pair_token(token: &str) -> bool {
    let Some(secret) = token.strip_prefix("poly_") else {
        return false;
    };
    secret.len() == 64 && secret.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl Gateway {
    /// Route une requête déjà lue. Toute réponse de l'API porte les en-têtes
    /// CORS, y compris les erreurs : un client qui échoue doit pouvoir lire
    /// pourquoi.
    pub async fn route(&self, request: HttpRequest) -> HttpResponse {
        let method = request.method.to_ascii_uppercase();
        if method == "OPTIONS" {
            return HttpResponse::empty(204).cors();
        }
        if method != "GET" && method != "POST" {
            return HttpResponse::text(405, "méthode non autorisée").cors();
        }
        if request.body.len() > crate::MAX_BODY_BYTES {
            return HttpResponse::text(413, "corps trop volumineux").cors();
        }
        // En mode authentifié, l'API exige un jeton porteur. Sans jeton, la
        // gateway reste un service de boucle locale : elle n'écoute pas
        // ailleurs (voir `validate_bind_addr`).
        if let Some(expected) = self.api_token.as_deref()
            && request.path.starts_with("/api/v1/")
            && !bearer_matches(request.header("authorization"), expected)
        {
            return HttpResponse::json(
                401,
                &json!({
                    "error": "api_token_required",
                    "message": "jeton d'API absent ou invalide"
                }),
            )
            .cors();
        }

        let path = request.path.as_str();
        let response = match (method.as_str(), path) {
            ("GET", "/api/v1/network/status") => {
                let status = self.snapshot().await;
                HttpResponse::json(200, &json!(status))
            }
            ("GET", "/api/v1/diagnostics") => {
                let report = self.diagnostics().await;
                HttpResponse::json(200, &json!(report))
            }
            ("GET", "/api/v1/services") => {
                HttpResponse::json(200, &json!({ "services": SERVICES }))
            }
            // Domaines locaux F1-API-01 : identité publique, daemon, ressources,
            // réglages lecture seule, usage (ledger), événements bornés.
            ("GET", "/api/v1/identity") => self.identity(),
            ("GET", "/api/v1/daemon") => self.daemon_hello().await,
            ("GET", "/api/v1/resources") => self.resources().await,
            ("GET", "/api/v1/settings") => self.settings(),
            ("POST", "/api/v1/settings") => self.update_settings(&request),
            ("GET", "/api/v1/usage") => self.usage().await,
            ("GET", "/api/v1/events") => self.events_page(&request.query),
            // Domaine nodes (F1-API-01) : liste des ancres appairées (données
            // publiques) et révocation locale bornée.
            ("GET", "/api/v1/nodes") => self.list_nodes().await,
            ("POST", "/api/v1/pair/request") => self.pair_request(&request.body).await,
            ("POST", "/api/v1/pair/accept") => self.pair_accept(&request.body).await,
            ("POST", "/api/v1/nodes/heartbeat") => self.heartbeat(&request.body).await,
            ("POST", "/api/v1/nodes/ping") => self.ping(&request.body).await,
            ("POST", "/api/v1/nodes/pong") => self.pong(&request.body).await,
            ("POST", path) if path.starts_with("/api/v1/nodes/") && path.ends_with("/revoke") => {
                self.revoke_node(path).await
            }
            // Plan de contrôle Compute : pools privés, jobs batch, baux de tâche.
            ("POST", "/api/v1/pools") => self.create_pool(&request.body).await,
            ("GET", "/api/v1/pools") => self.list_pools().await,
            ("POST", path) if path.starts_with("/api/v1/pools/") && path.ends_with("/members") => {
                self.add_pool_member(path, &request.body).await
            }
            ("GET", path) if path.starts_with("/api/v1/pools/") => self.get_pool(path).await,
            ("POST", "/api/v1/jobs") => self.create_job(&request.body).await,
            ("GET", "/api/v1/jobs") => self.list_jobs(&request.query).await,
            ("POST", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/cancel") => {
                self.cancel_job(path).await
            }
            ("POST", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/lease") => {
                self.lease_job(path, &request.body).await
            }
            ("POST", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/ack") => {
                self.acknowledge_job(path, &request.body).await
            }
            ("POST", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/start") => {
                self.start_job(path).await
            }
            ("POST", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/complete") => {
                self.complete_job_task(path, &request.body).await
            }
            ("POST", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/fail") => {
                self.fail_job_task(path, &request.body).await
            }
            ("GET", path) if path.starts_with("/api/v1/jobs/") && path.ends_with("/results") => {
                self.job_outputs(path).await
            }
            ("GET", path) if path.starts_with("/api/v1/jobs/") => self.get_job(path).await,
            ("POST", "/api/v1/tasks") => self.create_task(&request.body).await,
            ("GET", "/api/v1/tasks") => self.list_tasks(&request.query).await,
            ("POST", path) if path.starts_with("/api/v1/tasks/") && path.ends_with("/cancel") => {
                self.cancel_task(path).await
            }
            ("GET", path) if path.starts_with("/api/v1/tasks/") => self.get_task(path).await,
            ("GET", path) if path.starts_with("/api/v1/pair/qr/") => {
                let token = path.trim_start_matches("/api/v1/pair/qr/");
                self.pair_qr(token).await
            }
            ("GET", path) if path.starts_with("/api/v1/node/") => {
                let id = path.trim_start_matches("/api/v1/node/");
                self.node_info(id).await
            }
            // Une route d'API inconnue est une erreur de client, pas un fichier
            // du site : elle ne doit jamais retomber sur le disque.
            ("GET", path) if path.starts_with("/api/") => {
                HttpResponse::json(404, &json!({ "error": "route inconnue" }))
            }
            ("GET", path) => static_files::serve(&self.site_dir, path).await,
            _ => HttpResponse::json(404, &json!({ "error": "not_found" })),
        };

        response.cors()
    }

    async fn pair_request(&self, body: &[u8]) -> HttpResponse {
        let request: PairRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(_) => return HttpResponse::text(400, "corps JSON invalide"),
        };
        let device_name = request.device_name.trim();
        let kem_public_key_hex = request.kem_public_key_hex.trim();
        let sign_public_key_hex = request.sign_public_key_hex.trim();
        if device_name.is_empty() || kem_public_key_hex.is_empty() || sign_public_key_hex.is_empty()
        {
            return HttpResponse::text(
                400,
                "device_name, kem_public_key_hex et sign_public_key_hex sont requis",
            );
        }
        if device_name.len() > 128 || device_name.chars().any(char::is_control) {
            return HttpResponse::text(400, "device_name invalide");
        }
        // Pin both halves of the actual network identity, not arbitrary hex.
        if polygone_core::crypto::kem::KemPublicKey::from_hex(kem_public_key_hex).is_err() {
            return HttpResponse::text(400, "clé publique ML-KEM-1024 invalide");
        }
        if polygone_core::sign::PublicKey::from_hex(sign_public_key_hex).is_err() {
            return HttpResponse::text(400, "clé publique ML-DSA-65 invalide");
        }
        let now = now_secs();
        let mut pairs = self.pairs.write().await;
        pairs.retain(|_, pair| now.saturating_sub(pair.created_at) <= PAIR_TOKEN_TTL_SECS);
        if pairs.len() >= MAX_PENDING_PAIRINGS {
            return HttpResponse::text(429, "trop de demandes d'appairage en attente");
        }
        let token = loop {
            let token = format!("poly_{}", uuid_short());
            if !pairs.contains_key(&token) {
                break token;
            }
        };
        let pair = PairToken {
            token: token.clone(),
            device_name: device_name.to_string(),
            kem_public_key_hex: kem_public_key_hex.to_string(),
            sign_public_key_hex: sign_public_key_hex.to_string(),
            created_at: now,
        };
        pairs.insert(token.clone(), pair);
        // Le jeton est un secret porteur de capacité : il ne va JAMAIS dans
        // le bus d'événements, seul le nom d'appareil est public.
        self.events
            .emit("pair_request", json!({ "device_name": device_name }));

        HttpResponse::json(
            200,
            &json!({ "token": token, "expires_in_seconds": PAIR_TOKEN_TTL_SECS }),
        )
    }

    async fn pair_accept(&self, body: &[u8]) -> HttpResponse {
        let request: PairAcceptRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(_) => return HttpResponse::text(400, "un token d'appairage est requis"),
        };
        if !valid_pair_token(&request.token) {
            return HttpResponse::text(400, "token d'appairage invalide");
        }

        // Remove under the write lock: concurrent accept requests cannot use
        // the same bearer token twice. Unknown and expired tokens are uniform.
        let now = now_secs();
        let pair = self.pairs.write().await.remove(&request.token);
        let Some(pair) =
            pair.filter(|pair| now.saturating_sub(pair.created_at) <= PAIR_TOKEN_TTL_SECS)
        else {
            return HttpResponse::json(
                404,
                &json!({ "error": "token inconnu, expiré ou déjà utilisé" }),
            );
        };

        // The node id is derived from the signing key, not the KEM key: it is
        // the key that signs this node's envelopes.
        let node_id = match polygone_core::sign::node_id_from_sign_pk_hex(&pair.sign_public_key_hex)
        {
            Some(node_id) => node_id,
            None => return HttpResponse::text(400, "clé publique ML-DSA-65 invalide"),
        };
        let device_name = pair.device_name.clone();
        self.nodes.write().await.insert(
            node_id.clone(),
            NodeInfo {
                id: node_id.clone(),
                services: vec!["msg".into()],
                device_name: Some(pair.device_name),
                signing_key_hex: Some(pair.sign_public_key_hex),
                last_seen: now,
                latency_ms: None,
            },
        );
        self.events.emit(
            "pair_accepted",
            json!({ "node_id": node_id, "device_name": device_name }),
        );

        HttpResponse::json(200, &json!({ "ok": true }))
    }

    /// Vérifie une signature de nœud avec la clé **épinglée à l'appairage**.
    /// Le corps de la requête ne peut donc jamais choisir sa propre clé.
    async fn authenticate(
        &self,
        node_id: &str,
        message: &str,
        signature_hex: &str,
    ) -> Result<(), HttpResponse> {
        let signing_key_hex = {
            let nodes = self.nodes.read().await;
            match nodes.get(node_id) {
                Some(node) => match node.signing_key_hex.as_deref() {
                    Some(key) => key.to_string(),
                    None => {
                        return Err(HttpResponse::text(
                            403,
                            "nœud sans clé de signature épinglée",
                        ));
                    }
                },
                None => {
                    return Err(HttpResponse::json(
                        404,
                        &json!({ "error": "nœud inconnu — appairage requis" }),
                    ));
                }
            }
        };

        let signature_bytes = match hex::decode(signature_hex.trim()) {
            Ok(bytes) => bytes,
            Err(_) => return Err(HttpResponse::text(400, "signature_hex invalide")),
        };
        if signature_bytes.len() != polygone_core::sign::SIGNATURE_SIZE {
            return Err(HttpResponse::text(403, "signature ML-DSA-65 invalide"));
        }
        let public_key = match polygone_core::sign::PublicKey::from_hex(&signing_key_hex) {
            Ok(key) => key,
            Err(_) => {
                return Err(HttpResponse::text(
                    403,
                    "clé de signature épinglée illisible",
                ));
            }
        };
        let verifier = polygone_core::sign::Verifier::from_public(public_key);
        let signature = polygone_core::sign::Signature::from_bytes(&signature_bytes);
        if !verifier.verify(message.as_bytes(), &signature) {
            return Err(HttpResponse::text(403, "signature ML-DSA-65 invalide"));
        }
        Ok(())
    }

    /// Met à jour `last_seen` d'un nœud **appairé**, après vérification de sa
    /// signature ML-DSA-65 avec la clé épinglée. Un heartbeat inconnu ou mal
    /// signé ne touche ni la table ni le fichier.
    async fn heartbeat(&self, body: &[u8]) -> HttpResponse {
        let request: HeartbeatRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(_) => return HttpResponse::text(400, "corps JSON invalide"),
        };
        let now = now_secs();
        if now.abs_diff(request.timestamp) > HEARTBEAT_WINDOW_SECS {
            return HttpResponse::text(400, "horodatage hors fenêtre (±300 s)");
        }
        if let Err(response) = self
            .authenticate(
                &request.node_id,
                &heartbeat_message(&request.node_id, request.timestamp),
                &request.signature_hex,
            )
            .await
        {
            return response;
        }

        let snapshot = {
            let mut nodes = self.nodes.write().await;
            let Some(node) = nodes.get_mut(&request.node_id) else {
                return HttpResponse::json(
                    404,
                    &json!({ "error": "nœud inconnu — appairage requis" }),
                );
            };
            node.last_seen = now;
            nodes.clone()
        };
        self.persist_nodes(&snapshot).await;
        self.events.emit(
            "node_seen",
            json!({ "node_id": request.node_id, "last_seen": now }),
        );

        HttpResponse::json(
            200,
            &json!({ "ok": true, "node_id": request.node_id, "last_seen": now }),
        )
    }

    /// Demande un challenge de mesure. Le nœud doit être appairé et signer sa
    /// demande : un inconnu ne peut pas ouvrir de mesure.
    async fn ping(&self, body: &[u8]) -> HttpResponse {
        let request: HeartbeatRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(_) => return HttpResponse::text(400, "corps JSON invalide"),
        };
        let now = now_secs();
        if now.abs_diff(request.timestamp) > HEARTBEAT_WINDOW_SECS {
            return HttpResponse::text(400, "horodatage hors fenêtre (±300 s)");
        }
        if let Err(response) = self
            .authenticate(
                &request.node_id,
                &ping_message(&request.node_id, request.timestamp),
                &request.signature_hex,
            )
            .await
        {
            return response;
        }

        let challenge = uuid_short();
        self.pings.write().await.insert(
            request.node_id.clone(),
            PendingPing {
                challenge: challenge.clone(),
                issued_at: now,
            },
        );

        // Un ping est une preuve de vie, mais il ne crée aucune mesure.
        let snapshot = {
            let mut nodes = self.nodes.write().await;
            if let Some(node) = nodes.get_mut(&request.node_id) {
                node.last_seen = now;
            }
            nodes.clone()
        };
        self.persist_nodes(&snapshot).await;
        // Le challenge est à usage unique : il ne va pas dans le bus.
        self.events
            .emit("ping_issued", json!({ "node_id": request.node_id }));

        HttpResponse::json(
            200,
            &json!({ "ok": true, "challenge": challenge, "expires_in_seconds": PING_TTL_SECS }),
        )
    }

    /// Accepte un RTT **seulement** après un ping servi, une seule fois, dans
    /// les 30 s. La valeur est mesurée par le nœud (le seul à voir son chemin
    /// réseau) ; la gateway garantit qu'elle est fraîche et signée, pas qu'elle
    /// est honnête — c'est écrit dans `docs/EXECUTION_STATUS.md`.
    async fn pong(&self, body: &[u8]) -> HttpResponse {
        let request: PongRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(_) => return HttpResponse::text(400, "corps JSON invalide"),
        };
        let now = now_secs();
        if now.abs_diff(request.timestamp) > HEARTBEAT_WINDOW_SECS {
            return HttpResponse::text(400, "horodatage hors fenêtre (±300 s)");
        }
        if request.rtt_ms > MAX_RTT_MS {
            return HttpResponse::text(400, "rtt_ms hors bornes");
        }
        if let Err(response) = self
            .authenticate(
                &request.node_id,
                &pong_message(
                    &request.node_id,
                    request.timestamp,
                    &request.challenge,
                    request.rtt_ms,
                ),
                &request.signature_hex,
            )
            .await
        {
            return response;
        }

        let pending = {
            let pings = self.pings.read().await;
            pings
                .get(&request.node_id)
                .filter(|pending| pending.challenge == request.challenge)
                .cloned()
        };
        let Some(pending) = pending else {
            return HttpResponse::json(
                409,
                &json!({ "error": "aucun ping en attente pour ce challenge" }),
            );
        };
        if now.saturating_sub(pending.issued_at) > PING_TTL_SECS {
            self.pings.write().await.remove(&request.node_id);
            return HttpResponse::json(409, &json!({ "error": "ping expiré" }));
        }
        // Usage unique : un pong rejoué ne remplace pas la mesure suivante.
        self.pings.write().await.remove(&request.node_id);

        let snapshot = {
            let mut nodes = self.nodes.write().await;
            let Some(node) = nodes.get_mut(&request.node_id) else {
                return HttpResponse::json(
                    404,
                    &json!({ "error": "nœud inconnu — appairage requis" }),
                );
            };
            node.latency_ms = Some(request.rtt_ms);
            node.last_seen = now;
            nodes.clone()
        };
        self.persist_nodes(&snapshot).await;
        self.events.emit(
            "rtt_measured",
            json!({ "node_id": request.node_id, "rtt_ms": request.rtt_ms }),
        );

        HttpResponse::json(200, &json!({ "ok": true, "latency_ms": request.rtt_ms }))
    }

    async fn pair_qr(&self, token: &str) -> HttpResponse {
        if !valid_pair_token(token) {
            return HttpResponse::json(404, &json!({ "error": "token inconnu" }));
        }
        let now = now_secs();
        let mut pairs = self.pairs.write().await;
        let Some(pair) = pairs.get(token) else {
            return HttpResponse::json(404, &json!({ "error": "token inconnu" }));
        };
        if now.saturating_sub(pair.created_at) > PAIR_TOKEN_TTL_SECS {
            pairs.remove(token);
            return HttpResponse::json(404, &json!({ "error": "token expiré" }));
        }
        let deep_link = format!("polygone://pair/{}", pair.token);
        HttpResponse::json(200, &json!({ "deep_link": deep_link }))
    }

    async fn node_info(&self, id: &str) -> HttpResponse {
        let nodes = self.nodes.read().await;
        match nodes.get(id) {
            Some(node) => HttpResponse::json(200, &json!(node)),
            None => HttpResponse::json(404, &json!({ "error": "nœud inconnu" })),
        }
    }

    /// Liste les nœuds appairés. Chaque ancre ne porte que des données
    /// publiques : `signing_key_hex` est la clé de vérification, jamais une
    /// clé privée. Une table vide donne une liste vide, pas une donnée fictive.
    async fn list_nodes(&self) -> HttpResponse {
        let nodes = self.nodes.read().await;
        let now = now_secs();
        let mut list: Vec<serde_json::Value> = nodes
            .values()
            .map(|node| {
                json!({
                    "node_id": node.id,
                    "device_name": node.device_name,
                    "services": node.services,
                    "signing_key_hex": node.signing_key_hex,
                    "last_seen": node.last_seen,
                    "latency_ms": node.latency_ms,
                    "active": crate::status::is_active(node.last_seen, now),
                })
            })
            .collect();
        // Ordre stable : les nœuds les plus récemment vus d'abord.
        list.sort_by(|a, b| {
            b["last_seen"]
                .as_u64()
                .cmp(&a["last_seen"].as_u64())
                .then_with(|| a["node_id"].as_str().cmp(&b["node_id"].as_str()))
        });
        let active = list
            .iter()
            .filter(|node| node["active"].as_bool() == Some(true))
            .count();
        HttpResponse::json(
            200,
            &json!({
                "nodes": list,
                "count": nodes.len(),
                "active": active,
                "persisted": self.nodes_file.is_some(),
            }),
        )
    }

    /// Révoque un nœud : retire son ancre locale, puis persiste la table.
    /// La révocation est LOCALE : ce pair n'est plus approuvé sur cet hôte.
    /// Ce n'est pas un CRL distribué (limites : voir API-CONTRACTS.md).
    /// Un nœud inconnu donne 404 ; aucune écriture n'a lieu dans ce cas.
    async fn revoke_node(&self, path: &str) -> HttpResponse {
        let id = path
            .trim_start_matches("/api/v1/nodes/")
            .trim_end_matches("/revoke");
        if id.is_empty() || id.contains('/') {
            return HttpResponse::json(400, &json!({ "error": "node_id invalide" }));
        }
        let removed = self.nodes.write().await.remove(id);
        let Some(node) = removed else {
            return HttpResponse::json(404, &json!({ "error": "nœud inconnu" }));
        };
        // Persiste hors du verrou d'écriture : une I/O disque ne bloque pas
        // les autres opérations sur les nœuds.
        let snapshot = self.nodes.read().await.clone();
        self.persist_nodes(&snapshot).await;
        self.events.emit(
            "node_revoked",
            json!({ "node_id": id, "device_name": node.device_name }),
        );
        HttpResponse::json(200, &json!({ "ok": true, "node_id": id, "revoked": true }))
    }

    /// `GET /api/v1/identity` — identité publique locale (F1-API-01).
    ///
    /// Lecture seule de `~/.polygone/identity.json`, champs publics seulement.
    /// Absente → 404 explicite ; illisible → 500 explicite. Jamais de secret,
    /// jamais d'identité inventée.
    fn identity(&self) -> HttpResponse {
        match crate::local::read_public_identity(&self.local.identity_file) {
            Ok(value) => HttpResponse::json(200, &value),
            Err(crate::local::LocalError::Absent) => HttpResponse::json(
                404,
                &json!({
                    "error": "identity_absent",
                    "hint": "lancer polygone une fois pour créer l'identité locale"
                }),
            ),
            Err(crate::local::LocalError::Unreadable(detail))
            | Err(crate::local::LocalError::ConfigInvalid(detail))
            | Err(crate::local::LocalError::InvalidPatch(detail))
            | Err(crate::local::LocalError::WriteFailed(detail)) => HttpResponse::json(
                500,
                &json!({ "error": "identity_unreadable", "detail": detail }),
            ),
        }
    }

    /// `GET /api/v1/daemon` — résumé du `hello` : version, plateforme, tier,
    /// protocole négocié, capacités. Relais pur, mêmes erreurs typées.
    async fn daemon_hello(&self) -> HttpResponse {
        match crate::relay::hello(self.local.daemon_socket.clone()).await {
            Ok(info) => HttpResponse::json(200, &json!(info)),
            Err(error) => relay_error_response(error),
        }
    }

    /// `GET /api/v1/resources` — `status_response` du daemon relayé TEL QUEL :
    /// mêmes champs, mêmes omissions, mêmes unités. Le test de contrat compare
    /// cette réponse à celle du socket sur un vrai daemon.
    async fn resources(&self) -> HttpResponse {
        match crate::relay::status(self.local.daemon_socket.clone()).await {
            Ok(value) => HttpResponse::json(200, &value),
            Err(error) => relay_error_response(error),
        }
    }

    /// `GET /api/v1/settings` — configuration du daemon en LECTURE SEULE.
    /// Fichier absent → defaults produit avec `source: "defaults"`. Fichier
    /// invalide → 500 explicite, jamais de repli silencieux. Les écritures
    /// restent à la CLI (F1-SEC-02) : cette route ne mute rien.
    fn settings(&self) -> HttpResponse {
        match crate::local::read_settings(&self.local.config_file) {
            Ok(value) => HttpResponse::json(200, &value),
            Err(crate::local::LocalError::ConfigInvalid(detail)) => {
                HttpResponse::json(500, &json!({ "error": "config_invalid", "detail": detail }))
            }
            Err(crate::local::LocalError::Unreadable(detail)) => HttpResponse::json(
                500,
                &json!({ "error": "config_unreadable", "detail": detail }),
            ),
            Err(crate::local::LocalError::InvalidPatch(detail)) => {
                HttpResponse::json(500, &json!({ "error": "config_invalid", "detail": detail }))
            }
            Err(crate::local::LocalError::WriteFailed(detail)) => HttpResponse::json(
                500,
                &json!({ "error": "config_unreadable", "detail": detail }),
            ),
            Err(crate::local::LocalError::Absent) => HttpResponse::json(
                500,
                &json!({ "error": "config_unreadable", "detail": "fichier absent après lecture" }),
            ),
        }
    }

    /// `POST /api/v1/settings` — écriture bornée du palier et des plafonds.
    ///
    /// Deux garde-fous indépendants :
    /// - le corps est validé et écrit atomiquement par
    ///   [`crate::local::write_settings`] (champs inconnus refusés, bornes
    ///   `0..=100`, sauvegarde `daemon.toml.bak`) ;
    /// - une requête portant un `Origin` différent de l'hôte local est refusée.
    ///   Sans ce contrôle, une page web quelconque ouverte dans le navigateur
    ///   pourrait modifier les limites d'une gateway en loopback (CSRF).
    ///
    /// Les secrets d'identité ne sont pas modifiables ici : cette route ne
    /// touche que `daemon.toml`.
    fn update_settings(&self, request: &HttpRequest) -> HttpResponse {
        if !same_origin(request) {
            return HttpResponse::json(
                403,
                &json!({
                    "error": "cross_origin_refused",
                    "hint": "cette écriture n'accepte que l'origine locale"
                }),
            );
        }
        match crate::local::write_settings(&self.local.config_file, &request.body) {
            Ok(value) => {
                self.events.emit(
                    "settings_updated",
                    json!({
                        "tier": value["config"]["tier"],
                        "path": value["path"],
                    }),
                );
                HttpResponse::json(200, &value)
            }
            Err(crate::local::LocalError::InvalidPatch(detail)) => HttpResponse::json(
                400,
                &json!({ "error": "invalid_settings", "detail": detail }),
            ),
            Err(crate::local::LocalError::ConfigInvalid(detail)) => HttpResponse::json(
                409,
                &json!({
                    "error": "config_invalid",
                    "detail": detail,
                    "hint": "corriger daemon.toml avant de le modifier"
                }),
            ),
            Err(crate::local::LocalError::WriteFailed(detail)) => HttpResponse::json(
                500,
                &json!({ "error": "settings_write_failed", "detail": detail }),
            ),
            Err(crate::local::LocalError::Unreadable(detail)) => HttpResponse::json(
                500,
                &json!({ "error": "config_unreadable", "detail": detail }),
            ),
            Err(crate::local::LocalError::Absent) => HttpResponse::json(
                500,
                &json!({ "error": "config_unreadable", "detail": "fichier absent après écriture" }),
            ),
        }
    }

    /// `GET /api/v1/usage` — instantané du ledger : réservations ACTIVES,
    /// agrégats réservés, refus par motif. Pas un historique : le ledger
    /// évince les baux libérés/expirés, et cette route ne prétend pas le
    /// contraire. Daemon sans capacité `ledger` → 501.
    async fn usage(&self) -> HttpResponse {
        match crate::relay::usage(self.local.daemon_socket.clone()).await {
            Ok(value) => HttpResponse::json(200, &value),
            Err(error) => relay_error_response(error),
        }
    }

    /// `GET /api/v1/events?since=&limit=&kind=` — flux borné à curseur
    /// (F1-EVT-01). Ordre monotone, perte signalée par `gap`, backpressure
    /// côté client. Paramètres invalides ou inconnus → 400, jamais ignorés.
    fn events_page(&self, query: &str) -> HttpResponse {
        use crate::events::{EVENTS_DEFAULT_LIMIT, EVENTS_MAX_LIMIT};
        let mut since: u64 = 0;
        let mut limit = EVENTS_DEFAULT_LIMIT;
        let mut kind: Option<String> = None;
        for pair in query.split('&').filter(|part| !part.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            match key {
                "since" => match value.parse::<u64>() {
                    Ok(parsed) => since = parsed,
                    Err(_) => {
                        return HttpResponse::json(400, &json!({ "error": "invalid_since" }));
                    }
                },
                "limit" => match value.parse::<usize>() {
                    Ok(parsed) => limit = parsed.clamp(1, EVENTS_MAX_LIMIT),
                    Err(_) => {
                        return HttpResponse::json(400, &json!({ "error": "invalid_limit" }));
                    }
                },
                "kind" => {
                    if value.is_empty() || value.len() > 64 {
                        return HttpResponse::json(400, &json!({ "error": "invalid_kind" }));
                    }
                    kind = Some(value.to_string());
                }
                _ => {
                    return HttpResponse::json(
                        400,
                        &json!({ "error": "unknown_parameter", "parameter": key }),
                    );
                }
            }
        }
        HttpResponse::json(200, &json!(self.events.page(since, limit, kind.as_deref())))
    }

    /// Crée une tâche validée et publiée. La réponse dit explicitement qu'aucun
    /// exécuteur n'est branché : une tâche publiée n'est pas un calcul en cours.
    async fn create_task(&self, body: &[u8]) -> HttpResponse {
        let request: CreateTaskRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return task_error(StoreError::Invalid(format!(
                    "corps de tâche invalide : {error}"
                )));
            }
        };
        match self.tasks.create(request, now_secs()).await {
            Ok(task) => {
                let attached = self.tasks.executor_attached().await;
                HttpResponse::json(201, &json!({ "task": task, "executor_attached": attached }))
            }
            Err(error) => task_error(error),
        }
    }

    async fn list_tasks(&self, query: &str) -> HttpResponse {
        let (state, limit, offset) = match parse_task_query(query) {
            Ok(parsed) => parsed,
            Err(message) => return task_error(StoreError::Invalid(message)),
        };
        match self.tasks.list(state, limit, offset, now_secs()).await {
            Ok(page) => HttpResponse::json(200, &json!(page)),
            Err(error) => task_error(error),
        }
    }

    async fn get_task(&self, path: &str) -> HttpResponse {
        let id = path.trim_start_matches("/api/v1/tasks/");
        let Ok(id) = TaskId::parse(id) else {
            return task_error(StoreError::NotFound);
        };
        match self.tasks.get(id.as_str(), now_secs()).await {
            Ok(task) => {
                let attached = self.tasks.executor_attached().await;
                HttpResponse::json(200, &json!({ "task": task, "executor_attached": attached }))
            }
            Err(error) => task_error(error),
        }
    }

    async fn cancel_task(&self, path: &str) -> HttpResponse {
        let rest = path.trim_start_matches("/api/v1/tasks/");
        let Some(id) = rest.strip_suffix("/cancel") else {
            return task_error(StoreError::NotFound);
        };
        if id.contains('/') {
            return task_error(StoreError::NotFound);
        }
        let Ok(id) = TaskId::parse(id) else {
            return task_error(StoreError::NotFound);
        };
        match self.tasks.cancel(id.as_str(), now_secs()).await {
            Ok(task) => {
                let attached = self.tasks.executor_attached().await;
                HttpResponse::json(200, &json!({ "task": task, "executor_attached": attached }))
            }
            Err(error) => task_error(error),
        }
    }

    async fn create_pool(&self, body: &[u8]) -> HttpResponse {
        let request: CreatePoolRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps de pool invalide : {error}"
                )));
            }
        };
        match self.jobs.create_pool(request, now_secs()).await {
            Ok(pool) => HttpResponse::json(201, &json!({ "pool": pool })),
            Err(error) => job_error(error),
        }
    }

    async fn list_pools(&self) -> HttpResponse {
        HttpResponse::json(200, &json!({ "pools": self.jobs.list_pools().await }))
    }

    async fn get_pool(&self, path: &str) -> HttpResponse {
        let id = path.trim_start_matches("/api/v1/pools/");
        if id.is_empty() || id.contains('/') {
            return job_error(JobStoreError::NotFound("pool".into()));
        }
        match self.jobs.get_pool(id).await {
            Ok(pool) => HttpResponse::json(200, &json!({ "pool": pool })),
            Err(error) => job_error(error),
        }
    }

    async fn add_pool_member(&self, path: &str, body: &[u8]) -> HttpResponse {
        let rest = path.trim_start_matches("/api/v1/pools/");
        let Some(pool_id) = rest.strip_suffix("/members") else {
            return job_error(JobStoreError::NotFound("pool".into()));
        };
        if pool_id.is_empty() || pool_id.contains('/') {
            return job_error(JobStoreError::NotFound("pool".into()));
        }
        let request: AddMemberRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps de membre invalide : {error}"
                )));
            }
        };
        match self.jobs.add_member(pool_id, request).await {
            Ok(pool) => HttpResponse::json(200, &json!({ "pool": pool })),
            Err(error) => job_error(error),
        }
    }

    async fn create_job(&self, body: &[u8]) -> HttpResponse {
        let request: CreateJobRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps de job invalide : {error}"
                )));
            }
        };
        match self.jobs.create_job(request, now_secs()).await {
            Ok(job) => HttpResponse::json(201, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    async fn list_jobs(&self, query: &str) -> HttpResponse {
        let mut limit = DEFAULT_TASK_LIST_LIMIT;
        let mut offset = 0usize;
        for pair in query.split('&').filter(|part| !part.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            match key {
                "limit" => match value.parse::<usize>() {
                    Ok(parsed) if parsed > 0 && parsed <= MAX_TASK_LIST_LIMIT => limit = parsed,
                    _ => return job_error(JobStoreError::Invalid("limit hors bornes".into())),
                },
                "offset" => match value.parse::<usize>() {
                    Ok(parsed) => offset = parsed,
                    _ => return job_error(JobStoreError::Invalid("offset invalide".into())),
                },
                _ => {
                    return job_error(JobStoreError::Invalid(format!("paramètre inconnu : {key}")));
                }
            }
        }
        HttpResponse::json(
            200,
            &json!({ "jobs": self.jobs.list_jobs(limit, offset).await }),
        )
    }

    async fn get_job(&self, path: &str) -> HttpResponse {
        let id = path.trim_start_matches("/api/v1/jobs/");
        if id.is_empty() || id.contains('/') {
            return job_error(JobStoreError::NotFound("job".into()));
        }
        match self.jobs.get_job(id, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    async fn cancel_job(&self, path: &str) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/cancel") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        match self.jobs.cancel_job(&id, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    /// Sorties réellement produites pour un job. Un job sans sortie connue
    /// rend une liste vide, jamais des valeurs inventées.
    async fn job_outputs(&self, path: &str) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/results") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        match self.jobs.outputs(&id).await {
            Ok(results) => HttpResponse::json(200, &json!({ "job_id": id, "results": results })),
            Err(error) => job_error(error),
        }
    }

    async fn lease_job(&self, path: &str, body: &[u8]) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/lease") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        let request: LeaseRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps de bail invalide : {error}"
                )));
            }
        };
        match self.jobs.lease(&id, request, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    async fn acknowledge_job(&self, path: &str, body: &[u8]) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/ack") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        let request: WorkerRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps d'acquittement invalide : {error}"
                )));
            }
        };
        match self.jobs.acknowledge(&id, request, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    async fn start_job(&self, path: &str) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/start") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        match self.jobs.start_job(&id, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    async fn complete_job_task(&self, path: &str, body: &[u8]) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/complete") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        let request: TaskRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps de résultat invalide : {error}"
                )));
            }
        };
        match self.jobs.complete_task(&id, request, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }

    async fn fail_job_task(&self, path: &str, body: &[u8]) -> HttpResponse {
        let Some(id) = job_id_with_suffix(path, "/fail") else {
            return job_error(JobStoreError::NotFound("job".into()));
        };
        let request: FailRequest = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return job_error(JobStoreError::Invalid(format!(
                    "corps d'échec invalide : {error}"
                )));
            }
        };
        match self.jobs.fail_task(&id, request, now_secs()).await {
            Ok(job) => HttpResponse::json(200, &json!({ "job": job })),
            Err(error) => job_error(error),
        }
    }
}

/// Extrait l'identifiant d'un job d'un chemin terminé par `suffix`. Refuse un
/// identifiant vide ou un chemin supplémentaire.
fn job_id_with_suffix(path: &str, suffix: &str) -> Option<String> {
    let rest = path.strip_prefix("/api/v1/jobs/")?;
    let id = rest.strip_suffix(suffix)?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    Some(id.to_string())
}

/// Traduit une erreur de pool/job en réponse stable pour l'interface.
fn job_error(error: JobStoreError) -> HttpResponse {
    let (status, code) = match &error {
        JobStoreError::Invalid(_) => (400, "invalid_job_request"),
        JobStoreError::NotFound(_) => (404, "job_not_found"),
        JobStoreError::Conflict(_) => (409, "invalid_transition"),
        JobStoreError::Integrity(_) => (400, "integrity_mismatch"),
        JobStoreError::Full => (429, "too_many_jobs"),
        JobStoreError::Persistence(_) => (500, "job_storage_failure"),
    };
    HttpResponse::json(
        status,
        &json!({ "error": code, "message": error.to_string() }),
    )
}

/// Vrai si l'en-tête `Authorization` porte exactement le jeton attendu.
///
/// Comparaison à longueur constante : un jeton ne doit pas pouvoir être deviné
/// octet par octet à partir du temps de réponse du serveur.
fn bearer_matches(header: Option<&str>, expected: &str) -> bool {
    let Some(value) = header else {
        return false;
    };
    let Some(token) = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
    else {
        return false;
    };
    if token.len() != expected.len() {
        return false;
    }
    token
        .bytes()
        .zip(expected.bytes())
        .fold(0u8, |accumulator, (left, right)| {
            accumulator | (left ^ right)
        })
        == 0
}

/// Vrai si la requête vient de la page servie par ce gateway, ou d'un client
/// sans `Origin` (CLI, curl). Un `Origin` étranger est refusé : une page tierce
/// ne doit pas pouvoir modifier la configuration locale via le navigateur.
fn same_origin(request: &HttpRequest) -> bool {
    let Some(origin) = request.header("origin") else {
        return true;
    };
    let Some(host) = request.header("host") else {
        return false;
    };
    let authority = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"));
    authority.is_some_and(|authority| authority.eq_ignore_ascii_case(host))
}

/// Traduit une erreur du magasin en réponse stable pour l'interface.
fn task_error(error: StoreError) -> HttpResponse {
    let (status, code) = match &error {
        StoreError::Invalid(_) => (400, "invalid_task"),
        StoreError::NotFound => (404, "task_not_found"),
        StoreError::Conflict(_) => (409, "invalid_transition"),
        StoreError::Full => (429, "too_many_tasks"),
        StoreError::Persistence(_) => (500, "task_storage_failure"),
    };
    HttpResponse::json(
        status,
        &json!({ "error": code, "message": error.to_string() }),
    )
}

/// Traduit une erreur du relais daemon en réponse HTTP stable. Chaque cas
/// a son statut et son code : l'interface distingue « daemon absent » (503),
/// « protocole inattendu » (502), « capacité non supportée » (501) et « refus
/// explicite du daemon » (502). Jamais de 200 vide qui se lirait comme zéro.
fn relay_error_response(error: crate::relay::RelayError) -> HttpResponse {
    use crate::relay::RelayError;
    let (status, body) = match error {
        RelayError::Absent(detail) => (503, json!({ "error": "daemon_absent", "detail": detail })),
        RelayError::Protocol(detail) => {
            (502, json!({ "error": "daemon_protocol", "detail": detail }))
        }
        RelayError::Unsupported => (
            501,
            json!({
                "error": "ledger_unsupported",
                "hint": "ce daemon n'annonce pas la capacité ledger"
            }),
        ),
        RelayError::Refused { code, message } => (
            502,
            json!({ "error": "daemon_refused", "code": code, "message": message }),
        ),
    };
    HttpResponse::json(status, &body)
}

/// Analyse `state`, `limit` et `offset`. Toute clé inconnue, dupliquée ou
/// malformée est refusée : une pagination devinée vaut moins qu'une erreur.
fn parse_task_query(query: &str) -> Result<(Option<TaskState>, usize, usize), String> {
    let mut state = None;
    let mut limit = DEFAULT_TASK_LIST_LIMIT;
    let mut offset = 0usize;
    let mut seen = std::collections::HashSet::new();

    if !query.is_empty() {
        for pair in query.split('&') {
            if pair.is_empty() {
                return Err("paramètre vide".into());
            }
            let (key, value) = pair
                .split_once('=')
                .ok_or_else(|| format!("paramètre sans valeur : {pair}"))?;
            if !seen.insert(key) {
                return Err(format!("paramètre dupliqué : {key}"));
            }
            if value.is_empty() || value.contains('%') {
                return Err(format!("valeur invalide pour {key}"));
            }
            match key {
                "state" => {
                    state = Some(
                        TaskState::parse(value).ok_or_else(|| format!("état inconnu : {value}"))?,
                    );
                }
                "limit" => {
                    let parsed: usize = value
                        .parse()
                        .map_err(|_| format!("limit invalide : {value}"))?;
                    if parsed == 0 || parsed > MAX_TASK_LIST_LIMIT {
                        return Err("limit hors bornes".into());
                    }
                    limit = parsed;
                }
                "offset" => {
                    offset = value
                        .parse()
                        .map_err(|_| format!("offset invalide : {value}"))?;
                }
                _ => return Err(format!("paramètre inconnu : {key}")),
            }
        }
    }
    Ok((state, limit, offset))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn public_keys() -> (String, String) {
        let (kem_public, _) = polygone_core::crypto::kem::generate_keypair().unwrap();
        let sign_public = polygone_core::sign::generate_keypair()
            .unwrap()
            .verifier
            .public_key()
            .to_hex();
        (kem_public.to_hex(), sign_public)
    }

    fn gateway() -> Gateway {
        Gateway::new(PathBuf::from("."))
    }

    fn get(target: &str) -> HttpRequest {
        match target.split_once('?') {
            Some((path, query)) => HttpRequest::new("GET", path, Vec::new()).with_query(query),
            None => HttpRequest::new("GET", target, Vec::new()),
        }
    }

    fn post(path: &str, body: &str) -> HttpRequest {
        HttpRequest::new("POST", path, body.as_bytes().to_vec())
    }

    fn body_json(response: &HttpResponse) -> serde_json::Value {
        serde_json::from_slice(&response.body).unwrap()
    }

    /// Appaire un nœud par le flux réel (request + accept) et rend
    /// `(node_id, clé_publique_signature)`. Le node_id est dérivé de la clé
    /// ML-DSA-65, comme le fait `pair/accept` (ADR-0002).
    async fn pair_node(gateway: &Gateway, device_name: &str) -> (String, String) {
        let (kem_hex, sign_hex) = public_keys();
        let request = json!({
            "device_name": device_name,
            "kem_public_key_hex": kem_hex,
            "sign_public_key_hex": sign_hex,
        })
        .to_string();
        let response = gateway.route(post("/api/v1/pair/request", &request)).await;
        assert_eq!(response.status, 200, "pair/request");
        let token = body_json(&response)["token"].as_str().unwrap().to_string();
        let accept = json!({ "token": token }).to_string();
        let response = gateway.route(post("/api/v1/pair/accept", &accept)).await;
        assert_eq!(response.status, 200, "pair/accept");
        let node_id = polygone_core::sign::node_id_from_sign_pk_hex(&sign_hex).unwrap();
        (node_id, sign_hex)
    }

    #[tokio::test]
    async fn nodes_list_empty_is_honest() {
        let response = gateway().route(get("/api/v1/nodes")).await;
        assert_eq!(response.status, 200);
        let body = body_json(&response);
        assert_eq!(body["count"], 0);
        assert_eq!(body["active"], 0);
        assert!(body["nodes"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn nodes_list_shows_paired_node_public_only() {
        let gateway = gateway();
        let (node_id, sign_hex) = pair_node(&gateway, "appareil-test").await;
        let response = gateway.route(get("/api/v1/nodes")).await;
        assert_eq!(response.status, 200);
        let body = body_json(&response);
        assert_eq!(body["count"], 1);
        assert_eq!(body["active"], 1);
        let node = &body["nodes"][0];
        assert_eq!(node["node_id"], node_id);
        assert_eq!(node["device_name"], "appareil-test");
        assert_eq!(node["signing_key_hex"], sign_hex);
        assert_eq!(node["active"], true);
        // Aucun champ privé : la réponse ne porte que les champs publics connus.
        for key in node.as_object().unwrap().keys() {
            assert!(
                [
                    "node_id",
                    "device_name",
                    "services",
                    "signing_key_hex",
                    "last_seen",
                    "latency_ms",
                    "active"
                ]
                .contains(&key.as_str()),
                "champ inattendu (fuite potentielle) : {key}"
            );
        }
    }

    #[tokio::test]
    async fn revoke_removes_anchor_and_emits_event() {
        let gateway = gateway();
        let (node_id, _) = pair_node(&gateway, "a-revoquer").await;
        let response = gateway
            .route(post(&format!("/api/v1/nodes/{node_id}/revoke"), ""))
            .await;
        assert_eq!(response.status, 200);
        let body = body_json(&response);
        assert_eq!(body["ok"], true);
        assert_eq!(body["revoked"], true);
        assert_eq!(body["node_id"], node_id);
        // La table ne contient plus le nœud.
        let after = body_json(&gateway.route(get("/api/v1/nodes")).await);
        assert_eq!(after["count"], 0);
        // L'événement de révocation est émis et filtrable.
        let events = body_json(&gateway.route(get("/api/v1/events?kind=node_revoked")).await);
        let list = events["events"].as_array().unwrap();
        assert!(
            list.iter()
                .any(|e| e["kind"] == "node_revoked" && e["data"]["node_id"] == node_id),
            "événement node_revoked émis"
        );
    }

    #[tokio::test]
    async fn revoke_unknown_node_is_404() {
        let response = gateway()
            .route(post("/api/v1/nodes/inconnu/revoke", ""))
            .await;
        assert_eq!(response.status, 404);
    }

    #[tokio::test]
    async fn revoke_empty_id_is_400() {
        let response = gateway().route(post("/api/v1/nodes//revoke", "")).await;
        assert_eq!(response.status, 400);
    }

    #[tokio::test]
    async fn revoke_persists_removal() {
        let (dir, path) = temp_nodes_path("revoke");
        let gateway = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        let (node_id, _) = pair_node(&gateway, "persistant").await;
        // Flush l'ancre sur disque : pair/accept garde la mémoire, la
        // persistance est explicite (heartbeat ou flush).
        gateway
            .persist_nodes(&gateway.nodes.read().await.clone())
            .await;
        let on_disk: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert!(
            on_disk.get(&node_id).is_some(),
            "ancre présente avant révocation"
        );
        // Révoque via la route.
        let response = gateway
            .route(post(&format!("/api/v1/nodes/{node_id}/revoke"), ""))
            .await;
        assert_eq!(response.status, 200);
        // Recharge depuis le disque : le nœud a disparu.
        let reloaded = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        let after = body_json(&reloaded.route(get("/api/v1/nodes")).await);
        assert_eq!(after["count"], 0, "révocation persistée");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn revoke_blocks_heartbeat_of_the_revoked_node() {
        let gateway = gateway();
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let sign_hex = keys.verifier.public_key().to_hex();
        let node_id = polygone_core::sign::node_id_from_sign_pk_hex(&sign_hex).unwrap();
        seed_node(&gateway, &node_id, &sign_hex).await;
        // Avant révocation : le heartbeat signé est accepté.
        let response = gateway
            .route(post(
                "/api/v1/nodes/heartbeat",
                &heartbeat_body(&keys, &node_id, now_secs()),
            ))
            .await;
        assert_eq!(response.status, 200, "heartbeat avant révocation");
        // Révocation via la route.
        let response = gateway
            .route(post(&format!("/api/v1/nodes/{node_id}/revoke"), ""))
            .await;
        assert_eq!(response.status, 200);
        // Après révocation : l'ancre n'existe plus, le heartbeat est refusé.
        let response = gateway
            .route(post(
                "/api/v1/nodes/heartbeat",
                &heartbeat_body(&keys, &node_id, now_secs()),
            ))
            .await;
        assert_eq!(response.status, 404, "un nœud révoqué n'est plus approuvé");
    }

    #[tokio::test]
    async fn options_is_204_with_cors() {
        let response = gateway()
            .route(HttpRequest::new("OPTIONS", "/api/v1/services", Vec::new()))
            .await;

        assert_eq!(response.status, 204);
        assert!(
            response
                .extra_headers
                .iter()
                .any(|(name, value)| name == "Access-Control-Allow-Origin" && value == "*")
        );
    }

    fn temp_nodes_path(label: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "polygone-gateway-heartbeat-{label}-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("nodes.json");
        (dir, path)
    }

    async fn seed_node(gateway: &Gateway, id: &str, signing_key_hex: &str) {
        gateway.nodes.write().await.insert(
            id.to_string(),
            NodeInfo {
                id: id.to_string(),
                services: vec![],
                device_name: Some("heartbeat-test".into()),
                signing_key_hex: Some(signing_key_hex.to_string()),
                last_seen: 1,
                latency_ms: None,
            },
        );
    }

    fn heartbeat_body(keys: &polygone_core::sign::KeyPair, id: &str, timestamp: u64) -> String {
        let signature = keys
            .signer
            .sign(heartbeat_message(id, timestamp).as_bytes());
        json!({
            "node_id": id,
            "timestamp": timestamp,
            "signature_hex": hex::encode(signature.as_bytes()),
        })
        .to_string()
    }

    fn ping_body(keys: &polygone_core::sign::KeyPair, id: &str, timestamp: u64) -> String {
        let signature = keys.signer.sign(ping_message(id, timestamp).as_bytes());
        json!({
            "node_id": id,
            "timestamp": timestamp,
            "signature_hex": hex::encode(signature.as_bytes()),
        })
        .to_string()
    }

    fn pong_body(
        keys: &polygone_core::sign::KeyPair,
        id: &str,
        timestamp: u64,
        challenge: &str,
        rtt_ms: u64,
    ) -> String {
        let signature = keys
            .signer
            .sign(pong_message(id, timestamp, challenge, rtt_ms).as_bytes());
        json!({
            "node_id": id,
            "timestamp": timestamp,
            "challenge": challenge,
            "rtt_ms": rtt_ms,
            "signature_hex": hex::encode(signature.as_bytes()),
        })
        .to_string()
    }

    async fn issue_challenge(
        gateway: &Gateway,
        keys: &polygone_core::sign::KeyPair,
        id: &str,
    ) -> String {
        let response = gateway
            .route(post("/api/v1/nodes/ping", &ping_body(keys, id, now_secs())))
            .await;
        assert_eq!(response.status, 200, "ping accepté");
        let body: serde_json::Value = serde_json::from_slice(&response.body).unwrap();
        body["challenge"].as_str().unwrap().to_string()
    }

    #[tokio::test]
    async fn latency_populated_after_pong() {
        let (dir, path) = temp_nodes_path("latency");
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let silent = polygone_core::sign::generate_keypair().unwrap();
        let node_id = "aaaabbbbccccdddd";

        let gateway = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        seed_node(&gateway, node_id, &keys.verifier.public_key().to_hex()).await;
        seed_node(
            &gateway,
            "silencieux000000",
            &silent.verifier.public_key().to_hex(),
        )
        .await;

        let stamp = now_secs();
        let challenge = issue_challenge(&gateway, &keys, node_id).await;
        let response = gateway
            .route(post(
                "/api/v1/nodes/pong",
                &pong_body(&keys, node_id, stamp, &challenge, 42),
            ))
            .await;
        assert_eq!(response.status, 200, "pong accepté après ping");

        let nodes = gateway.nodes.read().await;
        assert_eq!(nodes[node_id].latency_ms, Some(42));
        // `last_seen` est horodaté par la gateway : il peut être postérieur au
        // timestamp du client si la requête traverse une frontière de seconde.
        assert!(nodes[node_id].last_seen >= stamp);
        assert_eq!(nodes["silencieux000000"].latency_ms, None);
        drop(nodes);
        assert_eq!(
            gateway.calculate_latency_median().await,
            Some(42),
            "la médiane ne doit utiliser que les nœuds mesurés"
        );
        drop(gateway);

        let reloaded = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        assert_eq!(
            reloaded.nodes.read().await[node_id].latency_ms,
            Some(42),
            "la mesure survit au redémarrage"
        );
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn pong_without_ping_is_refused() {
        let (dir, path) = temp_nodes_path("pong-sans-ping");
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let node_id = "1111222233334444";
        let gateway = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        seed_node(&gateway, node_id, &keys.verifier.public_key().to_hex()).await;

        let response = gateway
            .route(post(
                "/api/v1/nodes/pong",
                &pong_body(&keys, node_id, now_secs(), "deadbeef", 5),
            ))
            .await;
        assert_eq!(response.status, 409, "aucun ping n'a été servi");
        assert_eq!(gateway.nodes.read().await[node_id].latency_ms, None);
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn pong_replay_is_refused() {
        let (dir, path) = temp_nodes_path("pong-replay");
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let node_id = "5555666677778888";
        let gateway = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        seed_node(&gateway, node_id, &keys.verifier.public_key().to_hex()).await;

        let stamp = now_secs();
        let challenge = issue_challenge(&gateway, &keys, node_id).await;
        let body = pong_body(&keys, node_id, stamp, &challenge, 17);
        let first = gateway.route(post("/api/v1/nodes/pong", &body)).await;
        assert_eq!(first.status, 200);
        let second = gateway.route(post("/api/v1/nodes/pong", &body)).await;
        assert_eq!(second.status, 409, "un challenge ne sert qu'une fois");
        assert_eq!(gateway.nodes.read().await[node_id].latency_ms, Some(17));
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn heartbeat_survives_process_restart() {
        let (dir, path) = temp_nodes_path("restart");
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let node_id = "0123456789abcdef";
        let sign_public = keys.verifier.public_key().to_hex();

        let first = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        seed_node(&first, node_id, &sign_public).await;
        let stamp = now_secs();
        let response = first
            .route(post(
                "/api/v1/nodes/heartbeat",
                &heartbeat_body(&keys, node_id, stamp),
            ))
            .await;
        assert_eq!(response.status, 200, "heartbeat valide accepté");
        assert!(path.is_file(), "le heartbeat doit être écrit sur disque");
        drop(first);

        // Nouveau process : le nœud est rechargé depuis le fichier, pas d'une
        // table mémoire qui aurait disparu.
        let second = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        let nodes = second.nodes.read().await;
        let node = nodes.get(node_id).expect("nœud rechargé au démarrage");
        assert_eq!(node.last_seen, stamp);
        assert_eq!(node.signing_key_hex.as_deref(), Some(sign_public.as_str()));
        drop(nodes);
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn heartbeat_requires_valid_signature() {
        let (dir, path) = temp_nodes_path("signature");
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let attacker = polygone_core::sign::generate_keypair().unwrap();
        let node_id = "fedcba9876543210";

        let gateway = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        seed_node(&gateway, node_id, &keys.verifier.public_key().to_hex()).await;

        let response = gateway
            .route(post(
                "/api/v1/nodes/heartbeat",
                &heartbeat_body(&attacker, node_id, now_secs()),
            ))
            .await;
        assert_eq!(response.status, 403);
        let nodes = gateway.nodes.read().await;
        assert_eq!(nodes[node_id].last_seen, 1, "last_seen ne doit pas bouger");
        drop(nodes);
        assert!(!path.exists(), "un refus ne doit rien persister");

        // Un heartbeat d'un nœud jamais appairé est inconnu, pas « accepté ».
        let response = gateway
            .route(post(
                "/api/v1/nodes/heartbeat",
                &heartbeat_body(&attacker, "0000000000000000", now_secs()),
            ))
            .await;
        assert_eq!(response.status, 404);
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn heartbeat_outside_replay_window_is_refused() {
        let (dir, path) = temp_nodes_path("replay");
        let keys = polygone_core::sign::generate_keypair().unwrap();
        let node_id = "0011223344556677";
        let gateway = Gateway::with_nodes_file(PathBuf::from("."), Some(path.clone()));
        seed_node(&gateway, node_id, &keys.verifier.public_key().to_hex()).await;

        let stale = now_secs().saturating_sub(HEARTBEAT_WINDOW_SECS + 1);
        let response = gateway
            .route(post(
                "/api/v1/nodes/heartbeat",
                &heartbeat_body(&keys, node_id, stale),
            ))
            .await;
        assert_eq!(response.status, 400);
        assert_eq!(gateway.nodes.read().await[node_id].last_seen, 1);
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn unsupported_method_is_405() {
        let response = gateway()
            .route(HttpRequest::new("PUT", "/api/v1/services", Vec::new()))
            .await;

        assert_eq!(response.status, 405);
    }

    #[tokio::test]
    async fn unknown_api_route_is_404_json() {
        let response = gateway().route(get("/api/v1/nope")).await;
        assert_eq!(response.status, 404);
        assert_eq!(response.content_type, "application/json");
    }

    #[tokio::test]
    async fn services_table_is_honest() {
        let response = gateway().route(get("/api/v1/services")).await;
        assert_eq!(response.status, 200);

        let services = body_json(&response)["services"].clone();
        let services = services.as_array().unwrap();
        assert_eq!(services.len(), 5);

        let by_name = |name: &str| {
            services
                .iter()
                .find(|service| service["name"] == name)
                .cloned()
                .unwrap()
        };
        assert_eq!(by_name("msg")["state"], "live");
        assert_eq!(by_name("hide")["state"], "live");
        assert_eq!(by_name("petals")["state"], "partial");
        assert_eq!(by_name("serverless")["state"], "partial");
    }

    #[tokio::test]
    async fn pair_flow_registers_a_fresh_node() {
        let gateway = gateway();
        let (kem_public_key_hex, sign_public_key_hex) = public_keys();
        let expected_node_id = polygone_core::sign::node_id_from_sign_pk_hex(&sign_public_key_hex)
            .expect("valid signing key");
        let payload = json!({
            "device_name":"tv",
            "kem_public_key_hex": kem_public_key_hex,
            "sign_public_key_hex": sign_public_key_hex
        })
        .to_string();

        let response = gateway.route(post("/api/v1/pair/request", &payload)).await;
        assert_eq!(response.status, 200);
        let token = body_json(&response)["token"].as_str().unwrap().to_string();

        let response = gateway
            .route(get(&format!("/api/v1/pair/qr/{token}")))
            .await;
        assert_eq!(response.status, 200);
        assert_eq!(
            body_json(&response)["deep_link"],
            format!("polygone://pair/{token}")
        );

        let accept_payload = json!({ "token": token }).to_string();
        let response = gateway
            .route(post("/api/v1/pair/accept", &accept_payload))
            .await;
        assert_eq!(response.status, 200);

        // The bearer token is consumed and cannot be replayed.
        let response = gateway
            .route(post("/api/v1/pair/accept", &accept_payload))
            .await;
        assert_eq!(response.status, 404);
        let response = gateway
            .route(get(&format!("/api/v1/pair/qr/{token}")))
            .await;
        assert_eq!(response.status, 404);

        let status = body_json(&gateway.route(get("/api/v1/network/status")).await);
        assert_eq!(status["nodes"], 1);
        let nodes = gateway.nodes.read().await;
        assert!(nodes.contains_key(&expected_node_id));
        assert!(nodes[&expected_node_id].signing_key_hex.is_some());
        assert_eq!(nodes[&expected_node_id].device_name.as_deref(), Some("tv"));
        assert_eq!(status["active"], 1);
        // Aucune latence mesurée pour ce nœud : la médiane est `null`, pas 0.
        assert!(status["latency_ms_median"].is_null());
    }

    #[tokio::test]
    async fn pair_accept_requires_an_existing_unexpired_token() {
        let gateway = gateway();
        let response = gateway
            .route(post("/api/v1/pair/accept", r#"{"token":"poly_inconnu"}"#))
            .await;
        assert_eq!(response.status, 400);

        let response = gateway
            .route(post("/api/v1/pair/accept", r#"{"token":"poly_0000000000000000000000000000000000000000000000000000000000000000"}"#))
            .await;
        assert_eq!(response.status, 404);
        assert_eq!(
            body_json(&gateway.route(get("/api/v1/network/status")).await)["nodes"],
            0
        );
    }

    #[tokio::test]
    async fn expired_pair_token_is_removed_and_cannot_be_accepted() {
        let gateway = gateway();
        let token = format!("poly_{}", "a".repeat(64));
        gateway.pairs.write().await.insert(
            token.clone(),
            PairToken {
                token: token.clone(),
                device_name: "old-device".into(),
                kem_public_key_hex: public_keys().0,
                sign_public_key_hex: public_keys().1,
                created_at: now_secs().saturating_sub(PAIR_TOKEN_TTL_SECS + 1),
            },
        );
        let response = gateway
            .route(get(&format!("/api/v1/pair/qr/{token}")))
            .await;
        assert_eq!(response.status, 404);
        assert!(!gateway.pairs.read().await.contains_key(&token));
    }

    #[tokio::test]
    async fn concurrent_pair_acceptance_consumes_a_bearer_token_once() {
        let gateway = gateway();
        let (kem_public_key_hex, sign_public_key_hex) = public_keys();
        let expected_node_id = polygone_core::sign::node_id_from_sign_pk_hex(&sign_public_key_hex)
            .expect("valid signing key");
        let request = json!({
            "device_name":"phone",
            "kem_public_key_hex": kem_public_key_hex,
            "sign_public_key_hex": sign_public_key_hex
        })
        .to_string();
        let created = gateway.route(post("/api/v1/pair/request", &request)).await;
        let token = body_json(&created)["token"].as_str().unwrap().to_string();
        let body = format!("{{\"token\":\"{token}\"}}");
        let accept = |gateway: Gateway, body: String| async move {
            gateway
                .route(post("/api/v1/pair/accept", &body))
                .await
                .status
        };
        let (first, second) = tokio::join!(
            accept(gateway.clone(), body.clone()),
            accept(gateway.clone(), body.clone()),
        );
        let statuses = [first, second];
        assert_eq!(statuses.iter().filter(|status| **status == 200).count(), 1);
        assert_eq!(statuses.iter().filter(|status| **status == 404).count(), 1);
        assert_eq!(gateway.nodes.read().await.len(), 1);
        let node = gateway.nodes.read().await.values().next().unwrap().clone();
        assert_eq!(node.id, expected_node_id);
        assert!(node.signing_key_hex.is_some());
    }

    #[tokio::test]
    async fn unknown_pair_token_is_404() {
        let response = gateway().route(get("/api/v1/pair/qr/poly_inconnu")).await;
        assert_eq!(response.status, 404);
    }

    #[tokio::test]
    async fn invalid_json_is_400() {
        let response = gateway()
            .route(post("/api/v1/pair/request", "{pas du json"))
            .await;
        assert_eq!(response.status, 400);
    }

    #[tokio::test]
    async fn malformed_kem_or_signing_public_key_is_refused() {
        let (_kem, sign) = public_keys();
        let bad_kem = json!({
            "device_name": "tv",
            "kem_public_key_hex": "ab12",
            "sign_public_key_hex": sign
        })
        .to_string();
        let response = gateway()
            .route(post("/api/v1/pair/request", &bad_kem))
            .await;
        assert_eq!(response.status, 400);

        let (kem, _sign) = public_keys();
        let bad_sign = json!({
            "device_name": "tv",
            "kem_public_key_hex": kem,
            "sign_public_key_hex": "ab12"
        })
        .to_string();
        let response = gateway()
            .route(post("/api/v1/pair/request", &bad_sign))
            .await;
        assert_eq!(response.status, 400);
    }

    #[tokio::test]
    async fn empty_key_is_refused() {
        let payload =
            r#"{"device_name":"tv","kem_public_key_hex":"  ","sign_public_key_hex":"  "}"#;
        let response = gateway().route(post("/api/v1/pair/request", payload)).await;
        assert_eq!(response.status, 400);
    }

    #[tokio::test]
    async fn unknown_node_is_404() {
        let response = gateway().route(get("/api/v1/node/inexistant")).await;
        assert_eq!(response.status, 404);
    }

    #[tokio::test]
    async fn uptime_is_measured_not_decorative() {
        let gateway = gateway();
        let status = body_json(&gateway.route(get("/api/v1/network/status")).await);
        let uptime = status["uptime_seconds"].as_u64().unwrap();
        assert!(uptime < 60, "uptime inattendu : {uptime}");
    }

    fn task_body() -> String {
        json!({
            "owner": "ui-user",
            "kind": "echo",
            "input_hex": "68656c6c6f",
            "deadline_in_seconds": 300
        })
        .to_string()
    }

    #[tokio::test]
    async fn task_api_publishes_without_claiming_execution() {
        let gateway = gateway();
        let response = gateway.route(post("/api/v1/tasks", &task_body())).await;
        assert_eq!(response.status, 201);

        let payload = body_json(&response);
        assert_eq!(payload["task"]["state"], "published");
        assert_eq!(payload["task"]["spec"]["kind"], "echo");
        assert_eq!(payload["task"]["spec"]["input"], "68656c6c6f");
        assert_eq!(payload["executor_attached"], false);
        assert!(payload["task"]["result"].is_null());
        let id = payload["task"]["spec"]["id"].as_str().unwrap().to_string();
        assert!(id.starts_with("task_"));

        let fetched = body_json(&gateway.route(get(&format!("/api/v1/tasks/{id}"))).await);
        assert_eq!(fetched["task"]["state"], "published");

        let page = body_json(&gateway.route(get("/api/v1/tasks?limit=10")).await);
        assert_eq!(page["total"], 1);
        assert_eq!(page["tasks"][0]["spec"]["id"], id);
        assert_eq!(page["executor_attached"], false);

        let cancelled = gateway
            .route(post(&format!("/api/v1/tasks/{id}/cancel"), "{}"))
            .await;
        assert_eq!(cancelled.status, 200);
        assert_eq!(body_json(&cancelled)["task"]["state"], "cancelled");

        let again = gateway
            .route(post(&format!("/api/v1/tasks/{id}/cancel"), "{}"))
            .await;
        assert_eq!(again.status, 409);
        assert_eq!(body_json(&again)["error"], "invalid_transition");
    }

    #[tokio::test]
    async fn task_api_refuses_smuggled_state_and_bad_queries() {
        let gateway = gateway();

        // Un client ne peut pas fabriquer un état ou un résultat par le corps.
        let smuggled = json!({
            "owner": "ui-user",
            "kind": "echo",
            "state": "succeeded",
            "result": {"output": "", "output_hash": "00"}
        })
        .to_string();
        let response = gateway.route(post("/api/v1/tasks", &smuggled)).await;
        assert_eq!(response.status, 400);
        assert_eq!(body_json(&response)["error"], "invalid_task");

        let network = json!({
            "owner": "ui-user",
            "kind": "echo",
            "allow_network": true
        })
        .to_string();
        assert_eq!(
            gateway.route(post("/api/v1/tasks", &network)).await.status,
            400
        );

        for query in [
            "/api/v1/tasks?limit=0",
            "/api/v1/tasks?limit=1&limit=2",
            "/api/v1/tasks?state=done",
            "/api/v1/tasks?inconnu=1",
        ] {
            assert_eq!(gateway.route(get(query)).await.status, 400, "{query}");
        }

        assert_eq!(
            gateway.route(get("/api/v1/tasks/inconnue")).await.status,
            404
        );
        assert_eq!(
            gateway
                .route(post("/api/v1/tasks/inconnue/cancel", "{}"))
                .await
                .status,
            404
        );
        assert!(gateway.tasks.is_empty().await, "aucune tâche fantôme");
    }

    /// Gateway dont le fichier de configuration pointe dans un dossier
    /// temporaire : aucun test ne touche le `$HOME` de l'opérateur.
    fn gateway_with_local(tag: &str) -> (Gateway, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "polygone-gateway-settings-{tag}-{}-{}",
            std::process::id(),
            now_secs()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let local = crate::local::LocalPaths {
            identity_file: dir.join("identity.json"),
            config_file: dir.join("daemon.toml"),
            daemon_socket: dir.join("daemon.sock"),
        };
        (gateway().with_local(local), dir)
    }

    fn same_origin_post(path: &str, body: &str) -> HttpRequest {
        post(path, body).with_headers(vec![
            ("Host".into(), "127.0.0.1:8088".into()),
            ("Origin".into(), "http://127.0.0.1:8088".into()),
        ])
    }

    #[tokio::test]
    async fn settings_write_updates_a_real_file_and_emits_an_event() {
        let (gateway, dir) = gateway_with_local("write");
        let response = gateway
            .route(same_origin_post("/api/v1/settings", r#"{"tier":"eco"}"#))
            .await;
        assert_eq!(response.status, 200);
        let body = body_json(&response);
        assert_eq!(body["config"]["tier"], "eco");
        assert_eq!(body["source"], "file");

        let raw = std::fs::read_to_string(dir.join("daemon.toml")).unwrap();
        assert!(raw.contains("tier = \"eco\""), "{raw}");

        let events = body_json(
            &gateway
                .route(get("/api/v1/events?kind=settings_updated"))
                .await,
        );
        assert_eq!(events["events"][0]["kind"], "settings_updated");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn settings_write_refuses_a_foreign_origin_without_touching_the_file() {
        let (gateway, dir) = gateway_with_local("origin");
        let request = post("/api/v1/settings", r#"{"tier":"eco"}"#).with_headers(vec![
            ("Host".into(), "127.0.0.1:8088".into()),
            ("Origin".into(), "https://evil.example".into()),
        ]);
        let response = gateway.route(request).await;
        assert_eq!(response.status, 403);
        assert_eq!(body_json(&response)["error"], "cross_origin_refused");
        assert!(!dir.join("daemon.toml").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn settings_write_rejects_invalid_bodies_without_writing() {
        let (gateway, dir) = gateway_with_local("invalid");
        for body in [
            r#"{"tier":"turbo"}"#,
            r#"{"max_cpu_percent":150}"#,
            r#"{"unknown":1}"#,
            r#"{}"#,
        ] {
            let response = gateway.route(post("/api/v1/settings", body)).await;
            assert_eq!(response.status, 400, "{body}");
            assert_eq!(body_json(&response)["error"], "invalid_settings");
        }
        assert!(!dir.join("daemon.toml").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn settings_get_stays_read_only_and_reports_the_new_tier() {
        let (gateway, dir) = gateway_with_local("readback");
        let response = gateway
            .route(same_origin_post(
                "/api/v1/settings",
                r#"{"max_cpu_percent":25,"max_ram_percent":35,"max_bandwidth_percent":45,"max_gpu_percent":10}"#,
            ))
            .await;
        assert_eq!(response.status, 200);
        let body = body_json(&gateway.route(get("/api/v1/settings")).await);
        assert_eq!(body["config"]["tier"], "custom");
        assert_eq!(body["config"]["custom_limits"]["max_cpu_percent"], 25);
        std::fs::remove_dir_all(&dir).ok();
    }
}
