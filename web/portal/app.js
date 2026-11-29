/* ────────────────────────────────────────────────────────────────
   Polygone Portal — contrôleur
   Routage par hash, sondage borné, mutations réelles uniquement.
   Aucun secret n'est lu ni écrit par cette couche.
   ──────────────────────────────────────────────────────────────── */

import { api, copyText, snapshot, store } from "./api.js";
import { applyStatic, getLang, setLang, t } from "./i18n.js";
import { render } from "./views.js";

const $ = (selector) => document.querySelector(selector);
const view = $("#view");
const sidebar = $("#sidebar");
const scrim = $("#scrim");
const menuButton = $("#menu");
const refreshButton = $("#refresh");
const conn = $("#conn");
const connText = $("#conn-text");
const toasts = $("#toasts");

const DEFAULT_POLL = 5000;
const THEMES = ["system", "dark", "light"];

const ROUTE_META = {
  home: { eyebrow: { fr: "Accueil", en: "Home" }, title: { fr: "Centre de contrôle", en: "Control centre" } },
  favorites: { eyebrow: { fr: "Favoris", en: "Favorites" }, title: { fr: "Vos raccourcis", en: "Your shortcuts" } },
  services: { eyebrow: { fr: "Services", en: "Services" }, title: { fr: "Services Polygone", en: "Polygone services" } },
  service: { eyebrow: { fr: "Services", en: "Services" }, title: { fr: "Détail du service", en: "Service detail" } },
  settings: { eyebrow: { fr: "Paramètres", en: "Settings" }, title: { fr: "Identité et préférences", en: "Identity and preferences" } },
  network: { eyebrow: { fr: "Réseau", en: "Network" }, title: { fr: "Pairs et confiance", en: "Peers and trust" } },
  activity: { eyebrow: { fr: "Activité", en: "Activity" }, title: { fr: "Événements réels", en: "Real events" } },
  compute: { eyebrow: { fr: "Compute", en: "Compute" }, title: { fr: "Tâches et ressources", en: "Tasks and resources" } },
};

const state = {
  data: {},
  errors: {},
  at: 0,
  online: false,
  loading: true,
  busy: false,
  route: { name: "home" },
  favorites: loadFavorites(),
  theme: THEMES.includes(store.get("theme")) ? store.get("theme") : "system",
  pollMs: normalisePoll(store.get("poll")),
  eventFilter: "all",
  formDirty: false,
};

function normalisePoll(value) {
  const parsed = Number(value);
  return [3000, 5000, 10000, 30000].includes(parsed) ? parsed : DEFAULT_POLL;
}

function loadFavorites() {
  const raw = store.get("favorites", []);
  if (!Array.isArray(raw)) return [];
  return raw.filter(
    (entry) =>
      entry &&
      typeof entry.id === "string" &&
      typeof entry.href === "string" &&
      (entry.kind === "service" || entry.kind === "page"),
  );
}

function pick(value) {
  if (value == null) return "";
  if (typeof value === "string") return value;
  return value[getLang()] || value.fr || value.en || "";
}

/* ── Thème ─────────────────────────────────────────────────────── */

const media = window.matchMedia("(prefers-color-scheme: light)");

function resolvedTheme() {
  if (state.theme === "system") return media.matches ? "light" : "dark";
  return state.theme;
}

function applyTheme(theme, persist = true) {
  state.theme = THEMES.includes(theme) ? theme : "system";
  if (persist) store.set("theme", state.theme);
  const resolved = resolvedTheme();
  document.documentElement.dataset.theme = resolved;
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) meta.setAttribute("content", resolved === "dark" ? "#0f172a" : "#f6f8fc");
}

media.addEventListener("change", () => {
  if (state.theme === "system") applyTheme("system", false);
});

/* ── Routage ───────────────────────────────────────────────────── */

function resolveRoute() {
  const raw = location.hash.replace(/^#\/?/, "");
  const [name, param] = raw.split("/");
  if (!name) return { name: "home" };
  if (name === "services" && param) return { name: "service", param: decodeURIComponent(param) };
  if (["home", "favorites", "services", "settings", "network", "activity", "compute"].includes(name)) {
    return { name };
  }
  return { name: "notfound" };
}

function context() {
  return {
    ...state,
    lang: getLang(),
  };
}

function updateChrome() {
  const route = state.route;
  const meta = ROUTE_META[route.name] || { eyebrow: { fr: "Portal", en: "Portal" }, title: { fr: "", en: "" } };
  $("#eyebrow").textContent = pick(meta.eyebrow);
  $("#page-sub").textContent = pick(meta.title);
  document.title = `Polygone Portal — ${pick(meta.eyebrow)}`;

  for (const link of document.querySelectorAll("[data-route]")) {
    const active = link.dataset.route === route.name || (route.name === "service" && link.dataset.route === "services");
    if (active) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  }

  for (const button of document.querySelectorAll("[data-lang]")) {
    button.setAttribute("aria-pressed", String(button.dataset.lang === getLang()));
  }

  conn.dataset.state = state.online ? "online" : state.loading ? "unknown" : "offline";
  connText.textContent = state.online
    ? t("conn.online")
    : state.loading
      ? t("conn.connecting")
      : t("conn.down");

  const daemon = state.data.daemon;
  const version = daemon && daemon.daemon_version ? `daemon v${daemon.daemon_version}` : "—";
  $("#version").textContent = version;
}

function renderView({ focus = false } = {}) {
  updateChrome();
  view.innerHTML = render(context());
  syncTierFields();
  if (focus) view.focus({ preventScroll: true });
}

function navigate() {
  state.route = resolveRoute();
  state.formDirty = false;
  closeSidebar();
  renderView({ focus: true });
  window.scrollTo(0, 0);
}

/* ── Données ───────────────────────────────────────────────────── */

function hasDirtyForm() {
  const active = document.activeElement;
  return state.formDirty || Boolean(active && active.closest("form[data-form]"));
}

async function refresh({ force = false } = {}) {
  if (state.busy) return;
  state.busy = true;
  refreshButton.setAttribute("aria-busy", "true");
  try {
    const result = await snapshot();
    state.data = result.data;
    state.errors = result.errors;
    state.at = result.at;
    state.online = !result.errors.status;
    state.loading = false;
    if (force || !hasDirtyForm()) renderView();
    else updateChrome();
  } finally {
    state.busy = false;
    refreshButton.removeAttribute("aria-busy");
  }
}

let pollTimer = null;

function restartPolling() {
  if (pollTimer) clearInterval(pollTimer);
  pollTimer = setInterval(() => {
    if (!document.hidden) refresh();
  }, state.pollMs);
}

/* ── Retour utilisateur ────────────────────────────────────────── */

function toast(message, tone = "ok") {
  const node = document.createElement("div");
  node.className = "toast";
  node.dataset.tone = tone;
  node.setAttribute("role", "status");
  node.textContent = message;
  toasts.appendChild(node);
  setTimeout(() => {
    node.remove();
  }, 5200);
}

function formStatus(form, message, tone = "") {
  if (!form) return;
  const status = form.querySelector("[data-settings-status], [data-task-status]");
  if (!status) return;
  status.textContent = message;
  status.style.color = tone === "bad" ? "var(--bad)" : tone === "ok" ? "var(--ok)" : "";
}

function describeError(error) {
  if (!error) return "";
  if (error.code === "unreachable") return t("conn.down");
  if (error.code === "timeout") return getLang() === "en" ? "request timed out" : "délai dépassé";
  return `${error.code}${error.detail ? ` — ${error.detail}` : ""}`;
}

/* ── Confirmation ──────────────────────────────────────────────── */

function confirmAction({ title, text, confirmLabel, tone = "danger" }) {
  return new Promise((resolve) => {
    const dialog = $("#confirm");
    if (!dialog || typeof dialog.showModal !== "function") {
      resolve(window.confirm(`${title}\n\n${text}`));
      return;
    }
    $("#confirm-title").textContent = title;
    $("#confirm-text").textContent = text;
    const ok = $("#confirm-ok");
    ok.textContent = confirmLabel;
    ok.className = `btn btn--${tone}`;
    dialog.returnValue = "cancel";
    const onClose = () => {
      dialog.removeEventListener("close", onClose);
      resolve(dialog.returnValue === "confirm");
    };
    dialog.addEventListener("close", onClose);
    dialog.showModal();
    ok.focus();
  });
}

/* ── Mutations ─────────────────────────────────────────────────── */

async function revokeNode(id, name) {
  const ok = await confirmAction({
    title: getLang() === "en" ? "Revoke this device?" : "Révoquer cet appareil ?",
    text:
      getLang() === "en"
        ? `“${name}” will no longer be approved on this host. Heartbeats and pings from this device will be refused. This is a local revocation, not a distributed CRL.`
        : `« ${name} » ne sera plus approuvé sur cet hôte. Ses heartbeats et pings seront refusés. C'est une révocation locale, pas une CRL distribuée.`,
    confirmLabel: getLang() === "en" ? "Revoke" : "Révoquer",
  });
  if (!ok) return;
  try {
    await api.post(`/api/v1/nodes/${encodeURIComponent(id)}/revoke`);
    toast(getLang() === "en" ? "Device revoked locally." : "Appareil révoqué localement.");
    await refresh({ force: true });
  } catch (error) {
    toast(`${getLang() === "en" ? "Revocation failed" : "Échec de la révocation"} : ${describeError(error)}`, "bad");
  }
}

async function cancelTask(id) {
  const ok = await confirmAction({
    title: getLang() === "en" ? "Cancel this task?" : "Annuler cette tâche ?",
    text:
      getLang() === "en"
        ? "A non-terminal task can be cancelled. A task that already succeeded, failed, expired, or was cancelled cannot change."
        : "Une tâche non terminale peut être annulée. Une tâche déjà réussie, échouée, expirée ou annulée ne change plus.",
    confirmLabel: getLang() === "en" ? "Cancel task" : "Annuler la tâche",
    tone: "danger",
  });
  if (!ok) return;
  try {
    await api.post(`/api/v1/tasks/${encodeURIComponent(id)}/cancel`, {});
    toast(getLang() === "en" ? "Task cancelled." : "Tâche annulée.");
    await refresh({ force: true });
  } catch (error) {
    toast(`${getLang() === "en" ? "Cancellation failed" : "Échec de l'annulation"} : ${describeError(error)}`, "bad");
  }
}

function toggleFavorite(button) {
  const { kind, id, label, href } = button.dataset;
  if (!kind || !id || !href) return;
  const index = state.favorites.findIndex((entry) => entry.kind === kind && entry.id === id);
  if (index >= 0) {
    state.favorites.splice(index, 1);
    toast(getLang() === "en" ? "Removed from favorites." : "Retiré des favoris.");
  } else {
    state.favorites.push({ kind, id, label: label || id, href });
    toast(getLang() === "en" ? "Added to favorites." : "Ajouté aux favoris.");
  }
  store.set("favorites", state.favorites);
  renderView();
}

async function clearLocal() {
  const ok = await confirmAction({
    title: getLang() === "en" ? "Clear local preferences?" : "Effacer les préférences locales ?",
    text:
      getLang() === "en"
        ? "Favorites, theme, language, and refresh interval will be removed from this browser. The Polygone identity, the daemon configuration, and the gateway data are not touched."
        : "Les favoris, le thème, la langue et l'intervalle de rafraîchissement seront retirés de ce navigateur. L'identité Polygone, la configuration du daemon et les données de la gateway ne sont pas touchées.",
    confirmLabel: getLang() === "en" ? "Clear" : "Effacer",
  });
  if (!ok) return;
  for (const key of ["favorites", "theme", "poll", "lang"]) store.remove(key);
  state.favorites = [];
  state.theme = "system";
  state.pollMs = DEFAULT_POLL;
  applyTheme("system", false);
  setLang("fr");
  applyStatic();
  restartPolling();
  renderView();
  toast(getLang() === "en" ? "Local preferences cleared." : "Préférences locales effacées.");
}

async function submitSettings(form) {
  const data = new FormData(form);
  const tier = String(data.get("tier") || "");
  const payload = { tier };
  if (tier === "custom") {
    const fields = ["max_cpu_percent", "max_ram_percent", "max_bandwidth_percent", "max_gpu_percent"];
    for (const field of fields) {
      const raw = Number(data.get(field));
      if (!Number.isInteger(raw) || raw < 0 || raw > 100) {
        formStatus(form, getLang() === "en" ? "Each limit must be an integer between 0 and 100." : "Chaque plafond doit être un entier entre 0 et 100.", "bad");
        return;
      }
      payload[field] = raw;
    }
  }
  const button = form.querySelector("[data-save-settings]");
  if (button) button.disabled = true;
  formStatus(form, getLang() === "en" ? "Saving…" : "Enregistrement…");
  try {
    await api.post("/api/v1/settings", payload);
    state.formDirty = false;
    formStatus(form, getLang() === "en" ? "Saved and re-read." : "Enregistré et relu.", "ok");
    toast(getLang() === "en" ? "Limits saved. The daemon applies them at its next policy read." : "Limites enregistrées. Le daemon les applique à sa prochaine lecture de politique.");
    await refresh({ force: true });
  } catch (error) {
    formStatus(form, describeError(error), "bad");
    toast(`${getLang() === "en" ? "Save failed" : "Échec de l'enregistrement"} : ${describeError(error)}`, "bad");
  } finally {
    if (button) button.disabled = false;
  }
}

function hexEncode(value) {
  return Array.from(new TextEncoder().encode(value))
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
}

async function submitTask(form) {
  const data = new FormData(form);
  const owner = String(data.get("owner") || "").trim();
  const kind = String(data.get("kind") || "echo");
  const input = String(data.get("input") || "");
  const target = String(data.get("target_node") || "");
  const relay = String(data.get("relay") || "").trim();
  if (!owner) {
    formStatus(form, getLang() === "en" ? "An owner is required." : "Un propriétaire est requis.", "bad");
    return;
  }
  if (target && !relay) {
    formStatus(form, getLang() === "en" ? "Remote execution requires a relay address." : "L'exécution distante exige une adresse de relais.", "bad");
    return;
  }
  const payload = { owner, kind };
  if (input) payload.input_hex = hexEncode(input);
  if (target) {
    payload.target_node = target;
    payload.relay = relay;
    payload.verify_local = data.get("verify_local") === "on";
  }
  const button = form.querySelector("button[type=submit]");
  if (button) button.disabled = true;
  formStatus(form, getLang() === "en" ? "Creating…" : "Création…");
  try {
    const result = await api.post("/api/v1/tasks", payload);
    state.formDirty = false;
    const taskState = result && result.task ? result.task.state : "created";
    formStatus(form, `${getLang() === "en" ? "Created" : "Créée"} · ${taskState}`, "ok");
    toast(
      result && result.executor_attached
        ? getLang() === "en"
          ? "Task created and executed by the local executor."
          : "Tâche créée et exécutée par l'exécuteur local."
        : getLang() === "en"
          ? "Task created. No local executor is attached, so it stays published."
          : "Tâche créée. Aucun exécuteur local n'est attaché : elle reste publiée.",
      "ok",
    );
    await refresh({ force: true });
  } catch (error) {
    formStatus(form, describeError(error), "bad");
    toast(`${getLang() === "en" ? "Task creation failed" : "Échec de la création"} : ${describeError(error)}`, "bad");
  } finally {
    if (button) button.disabled = false;
  }
}

async function submitPool(form) {
  const data = new FormData(form);
  const name = String(data.get("name") || "").trim();
  const owner = String(data.get("owner") || "").trim();
  if (!name || !owner) {
    formStatus(form, getLang() === "en" ? "A name and an owner are required." : "Un nom et un propriétaire sont requis.", "bad");
    return;
  }
  const button = form.querySelector("button[type=submit]");
  if (button) button.disabled = true;
  formStatus(form, getLang() === "en" ? "Creating…" : "Création…");
  try {
    const result = await api.post("/api/v1/pools", { name, owner });
    const pool = result && result.pool ? result.pool : null;
    formStatus(form, `${getLang() === "en" ? "Created" : "Créé"} · ${pool ? pool.id : ""}`, "ok");
    toast(getLang() === "en" ? "Private pool created." : "Pool privé créé.", "ok");
    await refresh({ force: true });
  } catch (error) {
    formStatus(form, describeError(error), "bad");
    toast(`${getLang() === "en" ? "Pool creation failed" : "Échec de la création du pool"} : ${describeError(error)}`, "bad");
  } finally {
    if (button) button.disabled = false;
  }
}

async function addPoolMember(form) {
  const data = new FormData(form);
  const pool = String(data.get("pool_id") || "").trim();
  const node = String(data.get("node_id") || "").trim();
  if (!pool || !node) {
    formStatus(form, getLang() === "en" ? "A pool and a node identifier are required." : "Un pool et un identifiant de nœud sont requis.", "bad");
    return;
  }
  const button = form.querySelector("button[type=submit]");
  if (button) button.disabled = true;
  formStatus(form, getLang() === "en" ? "Adding…" : "Ajout…");
  try {
    const result = await api.post(`/api/v1/pools/${encodeURIComponent(pool)}/members`, { node_id: node });
    const members = result && result.pool && Array.isArray(result.pool.members) ? result.pool.members.length : null;
    formStatus(form, `${getLang() === "en" ? "Member recorded" : "Membre enregistré"}${members != null ? ` · ${members}` : ""}`, "ok");
    toast(getLang() === "en" ? "Trusted node added to the pool." : "Nœud de confiance ajouté au pool.", "ok");
    await refresh({ force: true });
  } catch (error) {
    formStatus(form, describeError(error), "bad");
    toast(`${getLang() === "en" ? "Adding the member failed" : "Échec de l'ajout du membre"} : ${describeError(error)}`, "bad");
  } finally {
    if (button) button.disabled = false;
  }
}

async function submitJob(form) {
  const data = new FormData(form);
  const pool = String(data.get("pool_id") || "").trim();
  const owner = String(data.get("owner") || "").trim();
  const name = String(data.get("name") || "").trim();
  const kind = String(data.get("kind") || "blake3");
  const taskCount = Number(data.get("task_count"));
  const maxOutput = Number(data.get("max_output_bytes"));
  const input = String(data.get("input") || "");
  if (!pool || !owner || !name) {
    formStatus(form, getLang() === "en" ? "Pool, owner, and name are required." : "Pool, propriétaire et nom sont requis.", "bad");
    return;
  }
  if (!Number.isInteger(taskCount) || taskCount < 1 || taskCount > 64) {
    formStatus(form, getLang() === "en" ? "Task count must be an integer between 1 and 64." : "Le nombre de tâches doit être un entier entre 1 et 64.", "bad");
    return;
  }
  if (!Number.isInteger(maxOutput) || maxOutput < 1) {
    formStatus(form, getLang() === "en" ? "Max output must be a positive integer." : "La sortie maximale doit être un entier positif.", "bad");
    return;
  }
  const button = form.querySelector("button[type=submit]");
  if (button) button.disabled = true;
  formStatus(form, getLang() === "en" ? "Submitting…" : "Soumission…");
  try {
    // No workload digest is sent: the gateway derives BLAKE3 from the exact
    // input bytes, so the browser never claims a hash it did not compute.
    const result = await api.post("/api/v1/jobs", {
      pool_id: pool,
      owner,
      name,
      kind,
      task_count: taskCount,
      max_output_bytes: maxOutput,
      input_hex: hexEncode(input),
    });
    const job = result && result.job ? result.job : null;
    const state = job ? job.state : "queued";
    formStatus(form, `${getLang() === "en" ? "Submitted" : "Soumis"} · ${state}`, "ok");
    toast(
      getLang() === "en"
        ? `Job submitted (${state}). The scheduler assigns one task at a time under a lease.`
        : `Job soumis (${state}). L'ordonnanceur assigne une tâche à la fois sous bail.`,
      "ok",
    );
    await refresh({ force: true });
  } catch (error) {
    formStatus(form, describeError(error), "bad");
    toast(`${getLang() === "en" ? "Job submission failed" : "Échec de la soumission"} : ${describeError(error)}`, "bad");
  } finally {
    if (button) button.disabled = false;
  }
}

async function cancelJob(id) {
  const ok = await confirmAction({
    title: getLang() === "en" ? "Cancel this job?" : "Annuler ce job ?",
    text:
      getLang() === "en"
        ? "Queued and running tasks are cancelled. A job that already reached a terminal state cannot change."
        : "Les tâches en file et en cours sont annulées. Un job déjà dans un état terminal ne change plus.",
    confirmLabel: getLang() === "en" ? "Cancel job" : "Annuler le job",
    tone: "danger",
  });
  if (!ok) return;
  try {
    await api.post(`/api/v1/jobs/${encodeURIComponent(id)}/cancel`, {});
    toast(getLang() === "en" ? "Job cancelled." : "Job annulé.");
    await refresh({ force: true });
  } catch (error) {
    toast(`${getLang() === "en" ? "Cancellation failed" : "Échec de l'annulation"} : ${describeError(error)}`, "bad");
  }
}

async function showJobResults(id, button) {
  const selector = window.CSS && CSS.escape ? CSS.escape(id) : id;
  const row = document.querySelector(`[data-results-row="${selector}"]`);
  const target = row ? row.querySelector("[data-results-for]") : null;
  if (!row || !target) return;
  if (!row.hidden && button && button.getAttribute("aria-expanded") === "true") {
    row.hidden = true;
    button.setAttribute("aria-expanded", "false");
    return;
  }
  row.hidden = false;
  if (button) button.setAttribute("aria-expanded", "true");
  target.textContent = getLang() === "en" ? "Reading…" : "Lecture…";
  try {
    const data = await api.get(`/api/v1/jobs/${encodeURIComponent(id)}/results`);
    const results = data && Array.isArray(data.results) ? data.results : [];
    if (!results.length) {
      target.textContent =
        getLang() === "en"
          ? "No output recorded for this job. A task that did not succeed has no stored output."
          : "Aucune sortie enregistrée pour ce job. Une tâche non réussie n'a pas de sortie stockée.";
      return;
    }
    target.textContent = results
      .map((entry) => {
        const label = `${entry.task_id || "?"} · ${entry.kind || "?"} · ${entry.output_len} B`;
        const hex = String(entry.output_hex || "");
        let body = "";
        try {
          const pairs = hex.match(/.{1,2}/g) || [];
          const bytes = new Uint8Array(pairs.map((pair) => parseInt(pair, 16)));
          body = new TextDecoder().decode(bytes);
        } catch {
          body = hex;
        }
        return `${label}\nblake3 ${entry.blake3}\n${body}`;
      })
      .join("\n\n");
  } catch (error) {
    target.textContent = describeError(error);
  }
}

/* ── Synchronisation de l'interface ────────────────────────────── */

function syncTierFields() {
  const form = document.querySelector('[data-form="settings"]');
  if (!form) return;
  const select = form.querySelector("[data-tier-select]");
  const fields = form.querySelector("[data-custom-fields]");
  if (!select || !fields) return;
  const custom = select.value === "custom";
  fields.hidden = !custom;
  for (const input of fields.querySelectorAll("[data-custom-limit]")) {
    input.disabled = !custom;
  }
}

function openSidebar(open) {
  sidebar.classList.toggle("is-open", open);
  scrim.hidden = !open;
  menuButton.setAttribute("aria-expanded", String(open));
  if (open) {
    const first = sidebar.querySelector(".nav__link");
    if (first) first.focus({ preventScroll: true });
  }
}

function closeSidebar() {
  openSidebar(false);
}

/* ── Événements ────────────────────────────────────────────────── */

document.addEventListener("click", (event) => {
  const target = event.target.closest("[data-action]");
  if (!target) return;
  const action = target.dataset.action;
  switch (action) {
    case "refresh":
      event.preventDefault();
      refresh({ force: true });
      break;
    case "copy":
      event.preventDefault();
      copyText(target.dataset.copy || "").then((ok) => {
        toast(ok ? t("action.copied") : t("action.copyFailed"), ok ? "ok" : "bad");
      });
      break;
    case "favorite":
      event.preventDefault();
      toggleFavorite(target);
      break;
    case "revoke":
      event.preventDefault();
      revokeNode(target.dataset.id, target.dataset.name);
      break;
    case "cancel-task":
      event.preventDefault();
      cancelTask(target.dataset.id);
      break;
    case "cancel-job":
      event.preventDefault();
      cancelJob(target.dataset.id);
      break;
    case "job-results":
      event.preventDefault();
      showJobResults(target.dataset.id, target);
      break;
    case "event-filter":
      event.preventDefault();
      state.eventFilter = target.dataset.filter || "all";
      renderView();
      break;
    case "clear-local":
      event.preventDefault();
      clearLocal();
      break;
    default:
      break;
  }
});

document.addEventListener("submit", (event) => {
  const form = event.target.closest("form[data-form]");
  if (!form) return;
  event.preventDefault();
  if (form.dataset.form === "settings") submitSettings(form);
  if (form.dataset.form === "task") submitTask(form);
  if (form.dataset.form === "pool") submitPool(form);
  if (form.dataset.form === "pool-member") addPoolMember(form);
  if (form.dataset.form === "job") submitJob(form);
});

document.addEventListener("input", (event) => {
  if (event.target.closest("form[data-form]")) state.formDirty = true;
});

document.addEventListener("change", (event) => {
  if (event.target.closest("form[data-form]")) state.formDirty = true;

  const tier = event.target.closest("[data-tier-select]");
  if (tier) syncTierFields();

  const pref = event.target.closest("[data-pref]");
  if (pref) {
    const value = pref.value;
    if (pref.dataset.pref === "theme") {
      applyTheme(value);
      renderView();
    } else if (pref.dataset.pref === "lang") {
      setLang(value);
      applyStatic();
      renderView();
    } else if (pref.dataset.pref === "poll") {
      state.pollMs = normalisePoll(value);
      store.set("poll", state.pollMs);
      restartPolling();
      renderView();
    }
  }
});

for (const button of document.querySelectorAll("[data-lang]")) {
  button.addEventListener("click", () => {
    setLang(button.dataset.lang);
    applyStatic();
    renderView();
  });
}

$("#theme").addEventListener("click", () => {
  const next = resolvedTheme() === "dark" ? "light" : "dark";
  applyTheme(next);
  renderView();
});

refreshButton.addEventListener("click", () => refresh({ force: true }));

menuButton.addEventListener("click", () => openSidebar(true));
$("#sidebar-close").addEventListener("click", closeSidebar);
scrim.addEventListener("click", closeSidebar);

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && sidebar.classList.contains("is-open")) {
    closeSidebar();
    menuButton.focus();
  }
});

window.addEventListener("hashchange", navigate);
window.addEventListener("online", () => refresh({ force: true }));
window.addEventListener("offline", () => {
  state.online = false;
  renderView();
});
document.addEventListener("visibilitychange", () => {
  if (!document.hidden) refresh();
});

/* ── Démarrage ─────────────────────────────────────────────────── */

applyTheme(state.theme, false);
applyStatic();
state.route = resolveRoute();
renderView();
refresh({ force: true });
restartPolling();

