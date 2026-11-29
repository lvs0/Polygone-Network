//! Client HTTP minimal pour joindre une gateway depuis un autre hôte.
//!
//! Le serveur n'a ni TLS ni authentification mutuelle : ce client parle
//! HTTP/1.1 en clair avec un jeton porteur, et refuse `https://` franchement
//! plutôt que de laisser croire à une confidentialité qu'il n'établit pas.
//!
//! Il n'existe que pour le plan de contrôle Compute : quelques requêtes JSON
//! courtes, une connexion par requête. Ce n'est pas un client généraliste.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const IO_TIMEOUT: Duration = Duration::from_secs(30);
/// Un résultat de tâche est borné par le contrat de sortie ; cette borne-ci
/// protège le client contre une réponse aberrante, pas contre un job légitime.
const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

/// Réponse HTTP brute : un statut et un corps, rien de deviné.
#[derive(Debug, Clone)]
pub struct HttpReply {
    pub status: u16,
    pub body: Vec<u8>,
}

impl HttpReply {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn json(&self) -> Result<serde_json::Value> {
        serde_json::from_slice(&self.body)
            .with_context(|| format!("réponse non JSON (statut {})", self.status))
    }

    /// Message lisible d'une réponse d'erreur, tel que le serveur l'a écrit.
    pub fn error_message(&self) -> String {
        if let Ok(value) = self.json()
            && let Some(message) = value.get("message").and_then(serde_json::Value::as_str)
        {
            return format!("{} ({})", message, self.status);
        }
        let text = String::from_utf8_lossy(&self.body).to_string();
        if text.trim().is_empty() {
            format!("statut {}", self.status)
        } else {
            format!("{text} ({})", self.status)
        }
    }
}

/// Client d'une gateway précise : une origine, un jeton, rien d'implicite.
#[derive(Clone)]
pub struct HttpClient {
    host: String,
    port: u16,
    authority: String,
    prefix: String,
    token: Option<String>,
}

impl std::fmt::Debug for HttpClient {
    /// Le jeton est un secret porteur : il n'apparaît jamais dans un journal,
    /// une trace de test ou un export de diagnostic.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HttpClient")
            .field("authority", &self.authority)
            .field("prefix", &self.prefix)
            .field("token", &self.token.as_ref().map(|_| "<masqué>"))
            .finish()
    }
}

impl HttpClient {
    /// `base_url` ressemble à `http://100.99.15.112:8088`.
    pub fn new(base_url: &str, token: Option<String>) -> Result<Self> {
        let base_url = base_url.trim().trim_end_matches('/');
        let Some(rest) = base_url.strip_prefix("http://") else {
            if base_url.starts_with("https://") {
                bail!(
                    "https:// n'est pas supporté par ce client : la gateway de l'alpha sert du HTTP sur un réseau de confiance — utilisez http://"
                );
            }
            bail!("adresse de gateway invalide (attendu http://hôte:port) : {base_url}");
        };
        let (authority, prefix) = match rest.find('/') {
            Some(index) => (&rest[..index], rest[index..].to_string()),
            None => (rest, String::new()),
        };
        if authority.is_empty() {
            bail!("adresse de gateway sans hôte : {base_url}");
        }
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) if !host.is_empty() => {
                let port = port
                    .parse::<u16>()
                    .with_context(|| format!("port invalide dans {authority}"))?;
                (host.to_string(), port)
            }
            _ => (authority.to_string(), 80),
        };
        Ok(Self {
            host,
            port,
            authority: authority.to_string(),
            prefix,
            token: token.filter(|value| !value.is_empty()),
        })
    }

    pub fn authority(&self) -> &str {
        &self.authority
    }

    /// Exécute une requête et rend la réponse, quel que soit son statut.
    pub async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&[u8]>,
    ) -> Result<HttpReply> {
        let target = format!("{}{}", self.prefix, path);
        let mut stream = tokio::time::timeout(
            CONNECT_TIMEOUT,
            TcpStream::connect((self.host.as_str(), self.port)),
        )
        .await
        .with_context(|| format!("délai de connexion à {}", self.authority))??;

        let mut head = format!(
            "{method} {target} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nAccept: application/json\r\n",
            self.authority
        );
        if let Some(token) = &self.token {
            head.push_str("Authorization: Bearer ");
            head.push_str(token);
            head.push_str("\r\n");
        }
        match body {
            Some(body) => {
                head.push_str("Content-Type: application/json\r\n");
                head.push_str(&format!("Content-Length: {}\r\n", body.len()));
            }
            None => head.push_str("Content-Length: 0\r\n"),
        }
        head.push_str("\r\n");

        let raw = tokio::time::timeout(IO_TIMEOUT, async {
            stream.write_all(head.as_bytes()).await?;
            if let Some(body) = body {
                stream.write_all(body).await?;
            }
            stream.flush().await?;
            let mut raw = Vec::new();
            let mut buffer = [0u8; 8192];
            loop {
                let read = stream.read(&mut buffer).await?;
                if read == 0 {
                    break;
                }
                raw.extend_from_slice(&buffer[..read]);
                if raw.len() > MAX_RESPONSE_BYTES {
                    bail!("réponse au-delà de {MAX_RESPONSE_BYTES} octets");
                }
            }
            Ok::<Vec<u8>, anyhow::Error>(raw)
        })
        .await
        .with_context(|| format!("délai d'E/S vers {}", self.authority))??;
        split_response(&raw, method, &target)
    }

    /// Requête GET dont on attend un succès.
    pub async fn get(&self, path: &str) -> Result<serde_json::Value> {
        let reply = self.request("GET", path, None).await?;
        if !reply.is_success() {
            bail!("GET {path} : {}", reply.error_message());
        }
        reply.json()
    }

    /// Requête POST JSON dont on attend un succès.
    pub async fn post(&self, path: &str, body: &serde_json::Value) -> Result<serde_json::Value> {
        let encoded = serde_json::to_vec(body).context("sérialisation du corps")?;
        let reply = self.request("POST", path, Some(&encoded)).await?;
        if !reply.is_success() {
            bail!("POST {path} : {}", reply.error_message());
        }
        reply.json()
    }
}

/// Découpe une réponse HTTP/1.1 brute. Refuse une réponse sans en-têtes plutôt
/// que de rendre un corps vide comme s'il était valide.
fn split_response(raw: &[u8], method: &str, target: &str) -> Result<HttpReply> {
    let Some(header_end) = find_headers_end(raw) else {
        bail!("réponse tronquée pour {method} {target} : aucun en-tête complet");
    };
    let head = String::from_utf8_lossy(&raw[..header_end]);
    let status_line = head.lines().next().unwrap_or_default();
    let mut parts = status_line.split_whitespace();
    let protocol = parts.next().unwrap_or_default();
    if !protocol.starts_with("HTTP/1.") {
        bail!("réponse non HTTP/1.1 pour {method} {target} : {status_line}");
    }
    let status = parts
        .next()
        .and_then(|code| code.parse::<u16>().ok())
        .with_context(|| format!("statut illisible dans « {status_line} »"))?;
    Ok(HttpReply {
        status,
        body: raw[header_end + 4..].to_vec(),
    })
}

fn find_headers_end(raw: &[u8]) -> Option<usize> {
    raw.windows(4).position(|window| window == b"\r\n\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_is_refused_instead_of_downgraded_silently() {
        let error = HttpClient::new("https://example.test:8088", None).unwrap_err();
        assert!(error.to_string().contains("https://"));
    }

    #[test]
    fn host_and_port_are_parsed_without_guessing() {
        let client = HttpClient::new("http://100.99.15.112:8088/", None).unwrap();
        assert_eq!(client.host, "100.99.15.112");
        assert_eq!(client.port, 8088);
        assert_eq!(client.prefix, "");
        let default_port = HttpClient::new("http://hope", None).unwrap();
        assert_eq!(default_port.port, 80);
    }

    #[test]
    fn a_truncated_response_is_an_error_not_an_empty_body() {
        let error =
            split_response(b"HTTP/1.1 200 OK\r\nContent-Length: 4", "GET", "/x").unwrap_err();
        assert!(error.to_string().contains("tronquée"));
    }

    #[test]
    fn the_body_is_taken_after_the_blank_line() {
        let reply = split_response(
            b"HTTP/1.1 201 Created\r\nX: y\r\n\r\n{\"a\":1}",
            "POST",
            "/x",
        )
        .unwrap();
        assert_eq!(reply.status, 201);
        assert_eq!(reply.body, b"{\"a\":1}");
        assert!(reply.is_success());
    }
}
