//! Polygone TUI — console terminal du plan de contrôle.
//!
//! Une seule règle : **ce qui s'affiche vient d'une route réelle**. La TUI
//! interroge la gateway (`/api/v1/daemon`, `resources`, `identity`, `settings`,
//! `usage`, `pools`, `jobs`, `events`, `network/status`) et rend chaque domaine
//! séparément. Un domaine en 503 — daemon absent — est affiché « daemon
//! absent » avec le message du serveur ; il n'est jamais transformé en zéro.
//!
//! ```text
//! polygone-tui                        # console interactive (gateway locale)
//! polygone-tui --gateway http://…     # autre gateway (jeton via --token)
//! polygone-tui --once                 # une frame sur stdout, sans terminal
//! ```
//!
//! Lecture seule, sauf l'annulation d'un job non terminal (`x`, confirmée).
//! La soumission de job reste au Portal : la TUI ne fabrique pas d'entrée.

use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use polygone_gateway::http_client::HttpClient;
use serde_json::Value;

const DEFAULT_GATEWAY: &str = "http://127.0.0.1:8088";
const REFRESH: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(200);
const MIN_WIDTH: usize = 40;
const MIN_HEIGHT: usize = 10;

// ── Domaines réels ───────────────────────────────────────────────────────────

/// Résultat d'une route : soit la valeur JSON, soit le message exact du serveur.
#[derive(Debug, Clone)]
enum Fetched {
    Ready(Value),
    Unavailable(String),
}

impl Fetched {
    fn value(&self) -> Option<&Value> {
        match self {
            Self::Ready(value) => Some(value),
            Self::Unavailable(_) => None,
        }
    }

    fn error(&self) -> Option<&str> {
        match self {
            Self::Ready(_) => None,
            Self::Unavailable(message) => Some(message),
        }
    }

    fn is_ready(&self) -> bool {
        matches!(self, Self::Ready(_))
    }
}

#[derive(Debug, Clone)]
struct Snapshot {
    gateway: String,
    fetched_at: u64,
    daemon: Fetched,
    resources: Fetched,
    identity: Fetched,
    settings: Fetched,
    usage: Fetched,
    pools: Fetched,
    jobs: Fetched,
    events: Fetched,
    network: Fetched,
}

impl Snapshot {
    #[cfg(test)]
    fn empty(gateway: &str) -> Self {
        let unavailable = || Fetched::Unavailable("non interrogé".to_string());
        Self {
            gateway: gateway.to_string(),
            fetched_at: 0,
            daemon: unavailable(),
            resources: unavailable(),
            identity: unavailable(),
            settings: unavailable(),
            usage: unavailable(),
            pools: unavailable(),
            jobs: unavailable(),
            events: unavailable(),
            network: unavailable(),
        }
    }

    /// La gateway répond-elle ? Deux domaines indépendants du daemon le disent.
    fn gateway_reachable(&self) -> bool {
        self.pools.is_ready() || self.events.is_ready() || self.settings.is_ready()
    }
}

async fn fetch_domain(client: &HttpClient, path: &str) -> Fetched {
    match client.request("GET", path, None).await {
        Ok(reply) if reply.is_success() => match reply.json() {
            Ok(value) => Fetched::Ready(value),
            Err(error) => Fetched::Unavailable(format!("réponse illisible : {error}")),
        },
        Ok(reply) => Fetched::Unavailable(explain_error(&reply)),
        Err(error) => Fetched::Unavailable(format!("{error:#}")),
    }
}

/// Une erreur 503 du daemon porte un code et un détail structurés : les
/// afficher lisiblement plutôt que jeter le JSON brut dans la frame.
fn explain_error(reply: &polygone_gateway::http_client::HttpReply) -> String {
    if let Ok(value) = reply.json() {
        let code = value.get("error").and_then(Value::as_str);
        let detail = value
            .get("message")
            .or_else(|| value.get("detail"))
            .and_then(Value::as_str);
        return match (code, detail) {
            (Some(code), Some(detail)) => {
                format!("{code} — {detail} (statut {})", reply.status)
            }
            (Some(code), None) => format!("{code} (statut {})", reply.status),
            (None, Some(detail)) => format!("{detail} (statut {})", reply.status),
            (None, None) => reply.error_message(),
        };
    }
    reply.error_message()
}

fn gather(rt: &tokio::runtime::Runtime, client: &HttpClient) -> Snapshot {
    let fetched_at = now_secs();
    let get = |path: &str| rt.block_on(fetch_domain(client, path));
    Snapshot {
        gateway: format!("http://{}", client.authority()),
        fetched_at,
        daemon: get("/api/v1/daemon"),
        resources: get("/api/v1/resources"),
        identity: get("/api/v1/identity"),
        settings: get("/api/v1/settings"),
        usage: get("/api/v1/usage"),
        pools: get("/api/v1/pools"),
        jobs: get("/api/v1/jobs?limit=50"),
        events: get("/api/v1/events?limit=50"),
        network: get("/api/v1/network/status"),
    }
}

async fn fetch_results(client: &HttpClient, job_id: &str) -> Fetched {
    fetch_domain(client, &format!("/api/v1/jobs/{job_id}/results")).await
}

async fn cancel_job(client: &HttpClient, job_id: &str) -> Result<()> {
    let path = format!("/api/v1/jobs/{job_id}/cancel");
    let reply = client.request("POST", &path, Some(b"{}")).await?;
    if reply.is_success() {
        Ok(())
    } else {
        bail!("{}", reply.error_message())
    }
}

// ── Lecture JSON tolérante ───────────────────────────────────────────────────

fn at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = value;
    for key in path {
        current = current.get(*key)?;
    }
    if current.is_null() {
        None
    } else {
        Some(current)
    }
}

fn text(value: &Value, path: &[&str]) -> Option<String> {
    match at(value, path)? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn number(value: &Value, path: &[&str]) -> Option<u64> {
    at(value, path)?.as_u64()
}

fn array_len(value: &Value, path: &[&str]) -> Option<usize> {
    at(value, path)?.as_array().map(Vec::len)
}

// ── Mise en forme ────────────────────────────────────────────────────────────

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days} j {hours:02} h {minutes:02} min")
    } else if hours > 0 {
        format!("{hours} h {minutes:02} min")
    } else if minutes > 0 {
        format!("{minutes} min {:02} s", seconds % 60)
    } else {
        format!("{seconds} s")
    }
}

fn format_age(now: u64, then: u64) -> String {
    if then == 0 {
        return "jamais".to_string();
    }
    let seconds = now.saturating_sub(then);
    if seconds < 2 {
        "à l'instant".to_string()
    } else if seconds < 60 {
        format!("il y a {seconds} s")
    } else {
        format!("il y a {} min", seconds / 60)
    }
}

/// Horodatage UTC sans dépendance : jours civils depuis l'époque (Hinnant).
fn format_timestamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    let (hour, minute, second) = (rest / 3_600, (rest % 3_600) / 60, rest % 60);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

fn format_bytes(bytes: u64) -> String {
    const GIB: f64 = 1_073_741_824.0;
    const MIB: f64 = 1_048_576.0;
    let value = bytes as f64;
    if value >= GIB {
        format!("{:.1} Go", value / GIB)
    } else if value >= MIB {
        format!("{:.0} Mo", value / MIB)
    } else {
        format!("{bytes} o")
    }
}

fn short_id(id: &str) -> String {
    let body = id.split_once('_').map(|(_, rest)| rest).unwrap_or(id);
    if body.len() <= 12 {
        format!("{}…", &body[..body.len().min(8)])
    } else {
        format!("{}…", &body[..12])
    }
}

fn truncate(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= width {
        return text.to_string();
    }
    if width == 1 {
        return "…".to_string();
    }
    let mut clipped: String = chars.into_iter().take(width - 1).collect();
    clipped.push('…');
    clipped
}

fn column(label: &str, value: &str, width: usize) -> String {
    format!(
        "  {:<14} {}",
        label,
        truncate(value, width.saturating_sub(17))
    )
}

// ── Jobs ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct JobView {
    id: String,
    name: String,
    kind: String,
    state: String,
    tasks_total: usize,
    tasks_done: usize,
    pool_id: String,
    last_error: Option<String>,
    created_at: Option<u64>,
}

impl JobView {
    fn is_terminal(&self) -> bool {
        matches!(
            self.state.as_str(),
            "succeeded" | "failed" | "cancelled" | "expired"
        )
    }

    fn marker(&self) -> &'static str {
        match self.state.as_str() {
            "succeeded" => "✓",
            "failed" => "✗",
            "cancelled" => "⊘",
            "expired" => "⌛",
            "running" => "▶",
            _ => "·",
        }
    }
}

fn job_rows(snapshot: &Snapshot) -> Vec<JobView> {
    let Some(value) = snapshot.jobs.value() else {
        return Vec::new();
    };
    let Some(jobs) = value.get("jobs").and_then(Value::as_array) else {
        return Vec::new();
    };
    jobs.iter()
        .map(|job| {
            let tasks_total = array_len(job, &["spec", "tasks"]).unwrap_or(0);
            let tasks_done = job
                .get("attempts")
                .and_then(Value::as_array)
                .map(|attempts| {
                    attempts
                        .iter()
                        .filter(|attempt| {
                            attempt.get("outcome").and_then(Value::as_str) == Some("succeeded")
                        })
                        .count()
                })
                .unwrap_or(0);
            JobView {
                id: text(job, &["spec", "id"]).unwrap_or_else(|| "job_?".to_string()),
                name: text(job, &["spec", "name"]).unwrap_or_else(|| "(sans nom)".to_string()),
                kind: text(job, &["spec", "tasks", "0", "kind"])
                    .or_else(|| {
                        job.get("spec")
                            .and_then(|spec| spec.get("tasks"))
                            .and_then(Value::as_array)
                            .and_then(|tasks| tasks.first())
                            .and_then(|task| text(task, &["kind"]))
                    })
                    .unwrap_or_else(|| "—".to_string()),
                state: text(job, &["state"]).unwrap_or_else(|| "?".to_string()),
                tasks_total,
                tasks_done,
                pool_id: text(job, &["spec", "pool_id"]).unwrap_or_default(),
                last_error: text(job, &["last_error"]),
                created_at: number(job, &["created_at"]),
            }
        })
        .collect()
}

fn pool_rows(snapshot: &Snapshot) -> Vec<(String, String, String, Vec<String>)> {
    let Some(value) = snapshot.pools.value() else {
        return Vec::new();
    };
    let Some(pools) = value.get("pools").and_then(Value::as_array) else {
        return Vec::new();
    };
    pools
        .iter()
        .map(|pool| {
            let members = pool
                .get("members")
                .and_then(Value::as_array)
                .map(|members| {
                    members
                        .iter()
                        .filter_map(|member| {
                            member
                                .as_str()
                                .map(str::to_string)
                                .or_else(|| text(member, &["node_id"]))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            (
                text(pool, &["name"]).unwrap_or_else(|| "(sans nom)".to_string()),
                text(pool, &["owner"]).unwrap_or_else(|| "—".to_string()),
                text(pool, &["id"]).unwrap_or_default(),
                members,
            )
        })
        .collect()
}

// ── État de l'interface ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Overview,
    Compute,
    Activity,
    Settings,
    Help,
}

impl Screen {
    const ALL: [Screen; 5] = [
        Screen::Overview,
        Screen::Compute,
        Screen::Activity,
        Screen::Settings,
        Screen::Help,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Vue",
            Self::Compute => "Calcul",
            Self::Activity => "Activité",
            Self::Settings => "Réglages",
            Self::Help => "Aide",
        }
    }

    fn next(self) -> Self {
        let index = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    fn previous(self) -> Self {
        let index = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone)]
struct Detail {
    job_id: String,
    name: String,
    fetched: Fetched,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Effect {
    None,
    Quit,
    Refresh,
    LoadResults,
    Cancel,
}

struct App {
    screen: Screen,
    snapshot: Snapshot,
    selected: usize,
    detail: Option<Detail>,
    armed_cancel: Option<String>,
    status: String,
    last_refresh: Instant,
}

impl App {
    fn new(snapshot: Snapshot) -> Self {
        Self {
            screen: Screen::Overview,
            snapshot,
            selected: 0,
            detail: None,
            armed_cancel: None,
            status: String::new(),
            last_refresh: Instant::now(),
        }
    }

    fn refresh(&mut self, snapshot: Snapshot) {
        self.snapshot = snapshot;
        self.last_refresh = Instant::now();
        let rows = job_rows(&self.snapshot).len();
        if self.selected >= rows {
            self.selected = rows.saturating_sub(1);
        }
    }

    fn selected_job(&self) -> Option<JobView> {
        job_rows(&self.snapshot).get(self.selected).cloned()
    }

    fn on_key(&mut self, key: KeyEvent) -> Effect {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Effect::Quit;
        }
        match key.code {
            KeyCode::Char('q') => return Effect::Quit,
            KeyCode::Char('1') => self.screen = Screen::Overview,
            KeyCode::Char('2') => self.screen = Screen::Compute,
            KeyCode::Char('3') => self.screen = Screen::Activity,
            KeyCode::Char('4') => self.screen = Screen::Settings,
            KeyCode::Char('?') => self.screen = Screen::Help,
            KeyCode::Tab => self.screen = self.screen.next(),
            KeyCode::BackTab => self.screen = self.screen.previous(),
            KeyCode::Esc => {
                if self.detail.take().is_none() {
                    self.armed_cancel = None;
                    if self.screen == Screen::Help {
                        self.screen = Screen::Overview;
                    }
                }
            }
            KeyCode::Char('r') => return Effect::Refresh,
            KeyCode::Down | KeyCode::Char('j') => {
                let rows = if self.screen == Screen::Compute {
                    job_rows(&self.snapshot).len()
                } else if self.screen == Screen::Activity {
                    array_len(
                        self.snapshot.events.value().unwrap_or(&Value::Null),
                        &["events"],
                    )
                    .unwrap_or(0)
                } else {
                    0
                };
                if rows > 0 {
                    self.selected = (self.selected + 1).min(rows - 1);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Enter if self.screen == Screen::Compute && self.detail.is_none() => {
                if self.selected_job().is_some() {
                    return Effect::LoadResults;
                }
            }
            KeyCode::Char('x') if self.screen == Screen::Compute && self.detail.is_none() => {
                if let Some(job) = self.selected_job() {
                    if job.is_terminal() {
                        self.status = format!(
                            "{} est {} : un job terminal ne s'annule pas.",
                            job.name, job.state
                        );
                        self.armed_cancel = None;
                    } else if self.armed_cancel.as_deref() == Some(job.id.as_str()) {
                        self.armed_cancel = None;
                        self.status = format!("annulation de {}…", job.name);
                        return Effect::Cancel;
                    } else {
                        self.armed_cancel = Some(job.id.clone());
                        self.status = format!("annuler {} ? appuyez à nouveau sur x.", job.name);
                    }
                }
            }
            _ => {}
        }
        Effect::None
    }
}

// ── Rendu ────────────────────────────────────────────────────────────────────

fn section_error(label: &str, message: &str, width: usize) -> String {
    format!(
        "  {label} : absent — {}",
        truncate(message, width.saturating_sub(20))
    )
}

fn render_overview(snapshot: &Snapshot, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push("Hôte".to_string());
    match snapshot.daemon.value() {
        Some(daemon) => {
            lines.push(column(
                "version",
                &text(daemon, &["daemon_version"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            lines.push(column(
                "plateforme",
                &text(daemon, &["platform"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            if let Some(uptime) = number(daemon, &["uptime_secs"]) {
                lines.push(column("disponibilité", &format_uptime(uptime), width));
            }
        }
        None => lines.push(section_error(
            "daemon",
            snapshot.daemon.error().unwrap_or("non interrogé"),
            width,
        )),
    }

    lines.push(String::new());
    lines.push("Ressources partagées".to_string());
    match snapshot.resources.value() {
        Some(resources) => {
            lines.push(column(
                "profil",
                &text(resources, &["tier"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            if let Some(cpu) = number(resources, &["max_cpu_percent"]) {
                lines.push(column("CPU max", &format!("{cpu} %"), width));
            }
            if let Some(ram) = number(resources, &["ram_capacity", "measured"]) {
                lines.push(column("RAM mesurée", &format_bytes(ram), width));
            }
            if let Some(ram) = number(resources, &["ram_capacity", "reservable"]) {
                lines.push(column("RAM réservable", &format_bytes(ram), width));
            }
            if let Some(storage) = number(resources, &["storage_capacity", "measured"]) {
                lines.push(column("stockage", &format_bytes(storage), width));
            } else {
                lines.push(column("stockage", "non mesuré", width));
            }
            if at(resources, &["shrinking"]).and_then(Value::as_bool) == Some(true) {
                lines.push(column("retrait", "en cours (shrinking)", width));
            }
        }
        None => lines.push(section_error(
            "ressources",
            snapshot.resources.error().unwrap_or("non interrogé"),
            width,
        )),
    }

    lines.push(String::new());
    lines.push("Réseau".to_string());
    match snapshot.network.value() {
        Some(network) => {
            let nodes = number(network, &["nodes"]).unwrap_or(0);
            let active = number(network, &["active"]).unwrap_or(0);
            lines.push(column(
                "pairs",
                &format!("{nodes} · actifs {active}"),
                width,
            ));
            let latency = match number(network, &["latency_ms_median"]) {
                Some(ms) => format!("{ms} ms (médiane)"),
                None => "aucune mesure".to_string(),
            };
            lines.push(column("latence", &latency, width));
        }
        None => lines.push(section_error(
            "réseau",
            snapshot.network.error().unwrap_or("non interrogé"),
            width,
        )),
    }

    lines.push(String::new());
    lines.push("Identité".to_string());
    match snapshot.identity.value() {
        Some(identity) => {
            lines.push(column(
                "pseudo",
                &text(identity, &["pseudo"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            lines.push(column(
                "nœud",
                &text(identity, &["node_id"])
                    .map(|id| short_id(&id))
                    .unwrap_or_else(|| "—".into()),
                width,
            ));
        }
        None => lines.push(section_error(
            "identité",
            snapshot.identity.error().unwrap_or("non interrogé"),
            width,
        )),
    }
    lines
}

fn render_compute(app: &App, width: usize) -> Vec<String> {
    if let Some(detail) = &app.detail {
        return render_results(detail, width);
    }
    let mut lines = Vec::new();
    let pools = pool_rows(&app.snapshot);
    match app.snapshot.pools.value() {
        Some(_) => {
            lines.push(format!("Pools privés ({})", pools.len()));
            if pools.is_empty() {
                lines.push("  aucun pool — créez-en un depuis le Portal.".to_string());
            }
            for (name, owner, id, members) in &pools {
                lines.push(format!(
                    "  • {:<22} propriétaire {} · {} membre(s) · {}",
                    truncate(name, 22),
                    truncate(owner, 16),
                    members.len(),
                    short_id(id)
                ));
                if !members.is_empty() {
                    lines.push(format!(
                        "    membres : {}",
                        truncate(&members.join(", "), width.saturating_sub(14))
                    ));
                }
            }
        }
        None => lines.push(section_error(
            "pools",
            app.snapshot.pools.error().unwrap_or("non interrogé"),
            width,
        )),
    }

    lines.push(String::new());
    let jobs = job_rows(&app.snapshot);
    match app.snapshot.jobs.value() {
        Some(_) => {
            lines.push(format!("Jobs batch ({})", jobs.len()));
            if jobs.is_empty() {
                lines.push("  aucun job — soumettez-en un depuis le Portal.".to_string());
            }
            for (index, job) in jobs.iter().enumerate() {
                let cursor = if index == app.selected { "›" } else { " " };
                lines.push(format!(
                    " {cursor} {} {:<22} {:<8} {}/{} tâche(s) · {}",
                    job.marker(),
                    truncate(&job.name, 22),
                    truncate(&job.kind, 8),
                    job.tasks_done,
                    job.tasks_total,
                    job.state
                ));
                let when = job
                    .created_at
                    .map(format_timestamp)
                    .unwrap_or_else(|| "date inconnue".to_string());
                lines.push(format!(
                    "     pool {} · job {} · {when}",
                    short_id(&job.pool_id),
                    short_id(&job.id)
                ));
                if let Some(error) = &job.last_error {
                    lines.push(format!(
                        "     dernière erreur : {}",
                        truncate(error, width.saturating_sub(23))
                    ));
                }
            }
            if !jobs.is_empty() {
                lines.push(String::new());
                lines.push("  Entrée : résultats · x : annuler le job sélectionné".to_string());
            }
        }
        None => lines.push(section_error(
            "jobs",
            app.snapshot.jobs.error().unwrap_or("non interrogé"),
            width,
        )),
    }
    lines
}

fn render_results(detail: &Detail, width: usize) -> Vec<String> {
    let mut lines = vec![format!(
        "Résultats — {} ({})",
        truncate(&detail.name, width.saturating_sub(30)),
        short_id(&detail.job_id)
    )];
    match detail.fetched.value() {
        Some(value) => {
            let results = value
                .get("results")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if results.is_empty() {
                lines.push("  aucune sortie stockée pour ce job.".to_string());
            }
            for result in results {
                let task = text(&result, &["task_id"]).unwrap_or_else(|| "?".into());
                let kind = text(&result, &["kind"]).unwrap_or_else(|| "?".into());
                let len = number(&result, &["output_len"]).unwrap_or(0);
                let hash = text(&result, &["blake3"]).unwrap_or_default();
                lines.push(format!(
                    "  {} {:<10} {:>6}  b3:{}",
                    short_id(&task),
                    truncate(&kind, 10),
                    format_bytes(len),
                    &hash[..hash.len().min(16)]
                ));
                if let Some(produced) = number(&result, &["produced_at"]) {
                    lines.push(format!("     produit {}", format_timestamp(produced)));
                }
            }
        }
        None => lines.push(section_error(
            "résultats",
            detail.fetched.error().unwrap_or("non interrogé"),
            width,
        )),
    }
    lines.push(String::new());
    lines.push("  Échap : revenir aux jobs".to_string());
    lines
}

fn render_activity(app: &App, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let events = app
        .snapshot
        .events
        .value()
        .and_then(|value| value.get("events"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    match app.snapshot.events.value() {
        Some(value) => {
            let capacity = number(value, &["capacity"]).unwrap_or(0);
            let dropped = number(value, &["dropped_total"]).unwrap_or(0);
            lines.push(format!(
                "Événements ({}) · capacité {} · perdus {}",
                events.len(),
                capacity,
                dropped
            ));
            if at(value, &["gap"]).and_then(Value::as_bool) == Some(true) {
                lines.push(
                    "  ⚠ perte signalée : des événements ont été évincés avant ce curseur."
                        .to_string(),
                );
            }
            if events.is_empty() {
                lines.push("  aucun événement.".to_string());
            }
            // Plus récent en haut : la sélection reste lisible.
            for event in events.iter().rev() {
                let id = number(event, &["id"]).unwrap_or(0);
                let kind = text(event, &["kind"]).unwrap_or_else(|| "?".into());
                let at = number(event, &["at"])
                    .map(format_timestamp)
                    .unwrap_or_default();
                lines.push(format!(
                    "  #{:<5} {:<24} {}",
                    id,
                    truncate(&kind, 24),
                    truncate(&at, width.saturating_sub(34))
                ));
            }
        }
        None => lines.push(section_error(
            "événements",
            app.snapshot.events.error().unwrap_or("non interrogé"),
            width,
        )),
    }
    lines
}

fn render_settings(snapshot: &Snapshot, width: usize) -> Vec<String> {
    let mut lines = vec!["Identité".to_string()];
    match snapshot.identity.value() {
        Some(identity) => {
            lines.push(column(
                "pseudo",
                &text(identity, &["pseudo"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            lines.push(column(
                "nœud",
                &text(identity, &["node_id"])
                    .map(|id| short_id(&id))
                    .unwrap_or_else(|| "—".into()),
                width,
            ));
        }
        None => lines.push(section_error(
            "identité",
            snapshot.identity.error().unwrap_or("non interrogé"),
            width,
        )),
    }

    lines.push(String::new());
    lines.push("Configuration (lecture seule)".to_string());
    match snapshot.settings.value() {
        Some(settings) => {
            lines.push(column(
                "source",
                &text(settings, &["source"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            lines.push(column(
                "profil",
                &text(settings, &["config", "tier"]).unwrap_or_else(|| "—".into()),
                width,
            ));
            if let Some(cpu) = number(settings, &["config", "safety", "max_cpu_percent"]) {
                lines.push(column("CPU max", &format!("{cpu} %"), width));
            }
            if let Some(ram) = text(settings, &["config", "safety", "min_free_ram_gb"]) {
                lines.push(column("RAM libre min", &format!("{ram} Go"), width));
            }
            lines.push(String::new());
            lines.push(
                "  Écriture : `polygone profil`, `polygone pause`, `polygone reprendre`."
                    .to_string(),
            );
        }
        None => lines.push(section_error(
            "réglages",
            snapshot.settings.error().unwrap_or("non interrogé"),
            width,
        )),
    }

    lines.push(String::new());
    lines.push("Consommation".to_string());
    match snapshot.usage.value() {
        Some(usage) => {
            let grants = array_len(usage, &["grants"]).unwrap_or(0);
            let refusals = array_len(usage, &["refusals"]).unwrap_or(0);
            lines.push(column("baux actifs", &grants.to_string(), width));
            lines.push(column("refus", &refusals.to_string(), width));
        }
        None => lines.push(section_error(
            "usage",
            snapshot.usage.error().unwrap_or("non interrogé"),
            width,
        )),
    }
    lines
}

fn render_help() -> Vec<String> {
    vec![
        "Touches".to_string(),
        "  1–4, Tab    changer d'écran          j / k, ↑ / ↓   défiler".to_string(),
        "  Entrée      résultats du job         x              annuler (2 fois)".to_string(),
        "  Échap       fermer / revenir         r              actualiser".to_string(),
        "  ?           cette aide               q              quitter".to_string(),
        String::new(),
        "Sources réelles".to_string(),
        "  /api/v1/daemon · resources · identity · settings · usage".to_string(),
        "  /api/v1/pools · jobs · jobs/{id}/results · events · network/status".to_string(),
        String::new(),
        "Limites assumées".to_string(),
        "  · la TUI n'invente aucune valeur : un 503 devient « daemon absent ».".to_string(),
        "  · pas de soumission de job ici (l'entrée se compose dans le Portal).".to_string(),
        "  · HTTP en clair sur boucle locale ; un hôte distant exige un jeton.".to_string(),
        "  · aucun calcul n'est lancé par la TUI : elle pilote le plan de contrôle.".to_string(),
    ]
}

fn render_existing(screen: Screen, app: &App, width: usize) -> Vec<String> {
    match screen {
        Screen::Overview => render_overview(&app.snapshot, width),
        Screen::Compute => render_compute(app, width),
        Screen::Activity => render_activity(app, width),
        Screen::Settings => render_settings(&app.snapshot, width),
        Screen::Help => render_help(),
    }
}

fn render(app: &App, width: usize, height: usize) -> Vec<String> {
    let width = width.max(MIN_WIDTH);
    let height = height.max(MIN_HEIGHT);
    let now = now_secs();
    let content_height = height.saturating_sub(6);

    let daemon_state = if app.snapshot.daemon.is_ready() {
        "daemon joignable"
    } else {
        "daemon absent"
    };
    let gateway_state = if app.snapshot.gateway_reachable() {
        "gateway joignable"
    } else {
        "gateway injoignable"
    };
    let header = format!(
        "⬡ POLYGONE — console   {daemon_state} · {gateway_state}   {}",
        truncate(&app.snapshot.gateway, width.saturating_sub(50))
    );
    let tabs = Screen::ALL
        .iter()
        .map(|screen| {
            if *screen == app.screen {
                format!("[{}]", screen.label())
            } else {
                format!(" {} ", screen.label())
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let tabs = format!(" {tabs}");
    let separator = "─".repeat(width);

    let mut lines = vec![
        truncate(&header, width),
        truncate(&tabs, width),
        separator.clone(),
    ];

    let mut content = render_existing(app.screen, app, width);
    if app.screen != Screen::Help
        && app.screen != Screen::Compute
        && app.status.is_empty()
        && let Some(daemon_error) = app.snapshot.daemon.error()
    {
        content.insert(
            0,
            format!("  ⚠ {}", truncate(daemon_error, width.saturating_sub(5))),
        );
        content.insert(1, String::new());
    }
    if !app.status.is_empty() {
        content.push(String::new());
        content.push(format!(
            "  {}",
            truncate(&app.status, width.saturating_sub(4))
        ));
    }
    while content.len() < content_height {
        content.push(String::new());
    }
    content.truncate(content_height);
    lines.extend(content);
    lines.push(separator);
    let footer = format!(
        " r actualiser · j/k défiler · Entrée résultats · x annuler · ? aide · q quitter   {} · {}",
        format_age(now, app.snapshot.fetched_at),
        if app.detail.is_some() {
            "Échap : revenir"
        } else {
            ""
        }
    );
    lines.push(truncate(footer.trim_end(), width));
    lines.into_iter().take(height).collect()
}

// ── Terminal ─────────────────────────────────────────────────────────────────

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Self> {
        if !io::stdout().is_terminal() {
            bail!("la TUI interactive exige un terminal ; utilisez --once pour une frame");
        }
        terminal::enable_raw_mode().context("mode terminal brut")?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, Hide).context("écran alternatif")?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen, Show);
    }
}

fn draw(stdout: &mut io::Stdout, app: &App, width: usize, height: usize) -> Result<()> {
    let frame = render(app, width, height);
    execute!(stdout, MoveTo(0, 0), Clear(ClearType::All)).context("effacement")?;
    write!(stdout, "{}", frame.join("\n")).context("écriture de la frame")?;
    stdout.flush().context("flush")?;
    Ok(())
}

// ── Options ──────────────────────────────────────────────────────────────────

fn parse_screen(value: &str) -> Result<Screen> {
    match value.to_ascii_lowercase().as_str() {
        "vue" | "overview" => Ok(Screen::Overview),
        "calcul" | "compute" => Ok(Screen::Compute),
        "activite" | "activité" | "activity" => Ok(Screen::Activity),
        "reglages" | "réglages" | "settings" => Ok(Screen::Settings),
        "aide" | "help" => Ok(Screen::Help),
        other => bail!("écran inconnu : {other} (vue, calcul, activite, reglages, aide)"),
    }
}

struct Options {
    gateway: String,
    token: Option<String>,
    once: bool,
    screen: Option<Screen>,
    help: bool,
    version: bool,
}

impl Options {
    fn parse(args: impl Iterator<Item = String>) -> Result<Self> {
        let mut options = Self {
            gateway: std::env::var("POLYGONE_GATEWAY_URL")
                .unwrap_or_else(|_| DEFAULT_GATEWAY.to_string()),
            token: std::env::var("POLYGONE_GATEWAY_TOKEN").ok(),
            once: false,
            screen: None,
            help: false,
            version: false,
        };
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--gateway" => {
                    options.gateway = args
                        .next()
                        .context("--gateway exige une URL (http://hôte:port)")?;
                }
                "--token" => {
                    options.token = Some(args.next().context("--token exige une valeur")?);
                }
                "--once" => options.once = true,
                "--screen" => {
                    let value = args
                        .next()
                        .context("--screen exige vue|calcul|activite|reglages|aide")?;
                    options.screen = Some(parse_screen(&value)?);
                }
                "--help" | "-h" => options.help = true,
                "--version" | "-V" => options.version = true,
                other => bail!("argument inconnu : {other} (voir --help)"),
            }
        }
        Ok(options)
    }
}

fn usage() -> &'static str {
    "polygone-tui — console terminal Polygone\n\n\
     USAGE:\n  polygone-tui [--gateway http://hôte:port] [--token JETON] [--once] [--screen ÉCRAN]\n\n\
     OPTIONS:\n  --gateway URL   gateway à interroger (défaut : http://127.0.0.1:8088)\n\
     --token JETON   jeton porteur si la gateway en exige un\n\
     --once          rend une frame sur stdout puis quitte (sans terminal)\n\
     --screen ÉCRAN  vue|calcul|activite|reglages|aide (défaut : vue)\n\
     -h, --help      cette aide\n\
     -V, --version   version installée\n\n\
     ENV:\n  POLYGONE_GATEWAY_URL, POLYGONE_GATEWAY_TOKEN\n"
}

fn run() -> Result<()> {
    let options = Options::parse(std::env::args().skip(1))?;
    if options.help {
        print!("{}", usage());
        return Ok(());
    }
    if options.version {
        println!("polygone-tui {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let client = HttpClient::new(&options.gateway, options.token.clone())
        .context("adresse de gateway invalide")?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("runtime tokio")?;
    let mut app = App::new(gather(&runtime, &client));
    if let Some(screen) = options.screen {
        app.screen = screen;
    }

    if options.once {
        let (width, height) = terminal::size().unwrap_or((100, 30));
        let frame = render(&app, width as usize, height as usize);
        let mut stdout = io::stdout();
        for line in frame {
            writeln!(stdout, "{line}")?;
        }
        stdout.flush()?;
        return Ok(());
    }

    let _guard = TerminalGuard::enter()?;
    let mut stdout = io::stdout();
    loop {
        let (width, height) = terminal::size().unwrap_or((100, 30));
        draw(&mut stdout, &app, width as usize, height as usize)?;

        let mut effect = Effect::None;
        if event::poll(POLL).context("attente d'événement")?
            && let Event::Key(key) = event::read().context("lecture d'événement")?
            && key.kind == KeyEventKind::Press
        {
            effect = app.on_key(key);
        }
        match effect {
            Effect::Quit => break,
            Effect::Refresh => {
                app.status = "actualisation…".to_string();
                let snapshot = gather(&runtime, &client);
                app.refresh(snapshot);
                app.status.clear();
            }
            Effect::LoadResults => {
                if let Some(job) = app.selected_job() {
                    let fetched = runtime.block_on(fetch_results(&client, &job.id));
                    app.detail = Some(Detail {
                        job_id: job.id,
                        name: job.name,
                        fetched,
                    });
                }
            }
            Effect::Cancel => {
                let armed = app.armed_cancel.take();
                if let Some(job_id) = armed {
                    match runtime.block_on(cancel_job(&client, &job_id)) {
                        Ok(()) => app.status = format!("job {} annulé.", short_id(&job_id)),
                        Err(error) => app.status = format!("annulation refusée : {error:#}"),
                    }
                    let snapshot = gather(&runtime, &client);
                    app.refresh(snapshot);
                }
            }
            Effect::None => {}
        }

        if app.last_refresh.elapsed() >= REFRESH {
            let snapshot = gather(&runtime, &client);
            let note = app.status.clone();
            app.refresh(snapshot);
            app.status = note;
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("polygone-tui : {error:#}");
        std::process::exit(1);
    }
}

// ── Tests (sans terminal) ────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ok(value: Value) -> Fetched {
        Fetched::Ready(value)
    }

    fn fixture() -> Snapshot {
        let mut snapshot = Snapshot::empty("http://127.0.0.1:8088");
        snapshot.fetched_at = 1_000;
        snapshot.daemon = ok(json!({
            "daemon_version": "2.1.0",
            "platform": "linux",
            "uptime_secs": 3_661
        }));
        snapshot.resources = ok(json!({
            "tier": "balanced",
            "max_cpu_percent": 85,
            "ram_capacity": { "measured": 17_179_869_184u64, "reservable": 12_884_901_888u64 },
            "storage_capacity": { "measured": 512_000_000_000u64 }
        }));
        snapshot.identity = ok(json!({
            "pseudo": "hope",
            "node_id": "node_0123456789abcdef0123456789abcdef"
        }));
        snapshot.settings = ok(json!({
            "source": "file",
            "config": { "tier": "balanced", "safety": { "max_cpu_percent": 85, "min_free_ram_gb": 4.0 } }
        }));
        snapshot.usage = ok(json!({ "grants": [], "refusals": [] }));
        snapshot.network = ok(json!({ "nodes": 1, "active": 1, "latency_ms_median": null }));
        snapshot.pools = ok(json!({
            "pools": [{
                "id": "pool_abcdef0123456789abcdef0123456789",
                "name": "lab",
                "owner": "hope",
                "members": ["hope", "cue-sandbox"]
            }]
        }));
        snapshot.jobs = ok(json!({
            "jobs": [{
                "state": "succeeded",
                "created_at": 1_795_554_135u64,
                "last_error": null,
                "attempts": [
                    { "task_id": "task_a", "outcome": "succeeded" },
                    { "task_id": "task_b", "outcome": "succeeded" }
                ],
                "spec": {
                    "id": "job_abcdef0123456789",
                    "name": "alpha demo",
                    "pool_id": "pool_abcdef0123456789abcdef0123456789",
                    "tasks": [ { "kind": "blake3" }, { "kind": "blake3" } ]
                }
            }]
        }));
        snapshot.events = ok(json!({
            "capacity": 512,
            "dropped_total": 0,
            "gap": true,
            "events": [
                { "id": 3, "kind": "pool_created", "at": 1_795_554_135u64 },
                { "id": 4, "kind": "job_created", "at": 1_795_554_140u64 }
            ]
        }));
        snapshot
    }

    fn screen_text(lines: &[String]) -> String {
        lines.join("\n")
    }

    #[test]
    fn uptime_is_human_and_never_zero_padded_forever() {
        assert_eq!(format_uptime(0), "0 s");
        assert_eq!(format_uptime(45), "45 s");
        assert_eq!(format_uptime(125), "2 min 05 s");
        assert_eq!(format_uptime(3_661), "1 h 01 min");
        assert_eq!(format_uptime(90_061), "1 j 01 h 01 min");
    }

    #[test]
    fn timestamps_are_utc_without_a_clock_dependency() {
        assert_eq!(format_timestamp(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(format_timestamp(86_400), "1970-01-02 00:00:00 UTC");
        assert_eq!(format_timestamp(1_795_554_135), "2026-11-24 21:02:15 UTC");
    }

    #[test]
    fn ids_and_text_are_clipped_to_the_terminal() {
        assert_eq!(short_id("job_abcdef0123456789"), "abcdef012345…");
        assert_eq!(truncate("court", 10), "court");
        assert_eq!(truncate("beaucoup trop long", 8), "beaucou…");
        assert_eq!(truncate("abc", 0), "");
    }

    #[test]
    fn an_absent_daemon_is_named_absent_never_zero() {
        let mut snapshot = Snapshot::empty("http://127.0.0.1:8088");
        snapshot.daemon = Fetched::Unavailable("daemon absent (503)".to_string());
        snapshot.resources = Fetched::Unavailable("daemon absent (503)".to_string());
        let text = screen_text(&render_overview(&snapshot, 100));
        assert!(
            text.contains("daemon : absent — daemon absent (503)"),
            "{text}"
        );
        assert!(text.contains("ressources : absent"), "{text}");
        assert!(!text.contains("0 %"), "aucun zéro inventé : {text}");
        assert!(!text.contains("RAM mesurée"), "{text}");
    }

    #[test]
    fn compute_lists_real_pools_jobs_and_counts() {
        let app = App::new(fixture());
        let text = screen_text(&render_compute(&app, 100));
        assert!(text.contains("Pools privés (1)"), "{text}");
        assert!(text.contains("lab"), "{text}");
        assert!(text.contains("hope, cue-sandbox"), "{text}");
        assert!(text.contains("alpha demo"), "{text}");
        assert!(text.contains("2/2 tâche(s)"), "{text}");
        assert!(text.contains("succeeded"), "{text}");
        assert!(text.contains("Entrée : résultats"), "{text}");
    }

    #[test]
    fn results_show_stored_outputs_and_absence_is_stated() {
        let detail = Detail {
            job_id: "job_abcdef0123456789".to_string(),
            name: "alpha demo".to_string(),
            fetched: ok(json!({
                "job_id": "job_abcdef0123456789",
                "results": [{
                    "task_id": "task_abcdef0123456789",
                    "kind": "blake3",
                    "output_hex": "6869",
                    "output_len": 64,
                    "blake3": "7510014c24b885e82108eaa2d3d01d11c07a72427c13edc88214b39ac797d0c3",
                    "produced_at": 1_795_554_135u64
                }]
            })),
        };
        let text = screen_text(&render_results(&detail, 100));
        assert!(text.contains("b3:7510014c24b885e8"), "{text}");
        assert!(text.contains("64 o"), "{text}");

        let empty = Detail {
            job_id: "job_x".to_string(),
            name: "vide".to_string(),
            fetched: ok(json!({ "job_id": "job_x", "results": [] })),
        };
        assert!(screen_text(&render_results(&empty, 100)).contains("aucune sortie stockée"));
    }

    #[test]
    fn activity_announces_a_gap_instead_of_pretending_continuity() {
        let app = App::new(fixture());
        let text = screen_text(&render_activity(&app, 100));
        assert!(text.contains("perte signalée"), "{text}");
        assert!(text.contains("job_created"), "{text}");
        assert!(text.contains("#4"), "{text}");
    }

    #[test]
    fn keys_switch_screens_and_footer_keeps_actions_visible() {
        let mut app = App::new(fixture());
        assert_eq!(app.screen, Screen::Overview);
        app.on_key(KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE));
        assert_eq!(app.screen, Screen::Compute);
        app.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(app.screen, Screen::Activity);
        app.on_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        assert_eq!(app.screen, Screen::Help);
        assert_eq!(
            app.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
            Effect::Quit
        );
        let frame = screen_text(&render(&App::new(fixture()), 100, 30));
        assert!(frame.contains("x annuler"), "{frame}");
        assert!(frame.contains("daemon joignable"), "{frame}");
    }

    #[test]
    fn cancelling_requires_two_presses_and_refuses_terminal_jobs() {
        let mut app = App::new(fixture());
        app.screen = Screen::Compute;
        // Le job du fixture est « succeeded » : aucune annulation possible.
        assert_eq!(
            app.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            Effect::None
        );
        assert!(app.armed_cancel.is_none());
        assert!(app.status.contains("terminal"), "{}", app.status);

        // Un job en cours s'arme, puis s'annule à la seconde pression.
        let mut snapshot = fixture();
        snapshot.jobs = ok(json!({
            "jobs": [{
                "state": "queued",
                "attempts": [],
                "spec": {
                    "id": "job_running",
                    "name": "en cours",
                    "pool_id": "pool_x",
                    "tasks": [ { "kind": "echo" } ]
                }
            }]
        }));
        let mut app = App::new(snapshot);
        app.screen = Screen::Compute;
        app.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        assert_eq!(app.armed_cancel.as_deref(), Some("job_running"));
        assert_eq!(
            app.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            Effect::Cancel
        );
        assert!(app.armed_cancel.is_none());
    }

    #[test]
    fn a_narrow_terminal_never_panics_and_keeps_the_header() {
        let app = App::new(fixture());
        let frame = render(&app, 5, 3);
        assert!(!frame.is_empty());
        assert!(frame[0].contains("POLYGONE"));
        assert!(frame.len() <= 10);
    }
}
