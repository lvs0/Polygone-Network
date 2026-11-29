/* ────────────────────────────────────────────────────────────────
   Polygone Portal — vues
   Chaque valeur affichée vient d'une route réelle. Une donnée
   absente s'écrit « — » et son motif est nommé ; aucun zéro de
   remplissage, aucun graphique inventé.
   ──────────────────────────────────────────────────────────────── */

import {
  DASH,
  ago,
  bytes,
  clock,
  dateTime,
  fingerprint,
  finite,
  mbps,
  percent,
  uptime,
} from "./api.js";
import { getLang, pick } from "./i18n.js";

const esc = (value) =>
  String(value ?? "").replace(/[&<>"']/g, (char) => ({
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
    '"': "&quot;",
    "'": "&#39;",
  })[char]);

const T = (fr, en) => pick({ fr, en });
const text = (value) => esc(pick(value));

function val(ctx, domain) {
  return ctx.data[domain] ?? null;
}

function failed(ctx, domain) {
  return ctx.errors[domain] || null;
}

function isFavorite(ctx, kind, id) {
  return (ctx.favorites || []).some((entry) => entry.kind === kind && entry.id === id);
}

function star(ctx, kind, id, label, href) {
  const active = isFavorite(ctx, kind, id);
  return `<button class="icon-btn" type="button" data-action="favorite" data-kind="${esc(kind)}" data-id="${esc(id)}" data-label="${esc(label)}" data-href="${esc(href)}" aria-pressed="${active}" title="${active ? T("Retirer des favoris", "Remove from favorites") : T("Ajouter aux favoris", "Add to favorites")}" aria-label="${active ? T("Retirer des favoris", "Remove from favorites") : T("Ajouter aux favoris", "Add to favorites")}">
    <svg viewBox="0 0 24 24" width="17" height="17" fill="${active ? "currentColor" : "none"}" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z"/></svg>
  </button>`;
}

function chip(tone, label) {
  return `<span class="chip chip--${esc(tone)}"><span class="chip__dot" aria-hidden="true"></span>${esc(label)}</span>`;
}

function stateChip(state, ctx) {
  const map = {
    live: ["ok", T("Disponible", "Available")],
    partial: ["warn", T("Partiel", "Partial")],
    unknown: ["unknown", T("Non mesuré", "Unmeasured")],
    absent: ["bad", T("Indisponible", "Unavailable")],
    error: ["bad", T("Erreur", "Error")],
  };
  const [tone, label] = map[state] || ["unknown", String(state || DASH)];
  return chip(tone, label);
}

function copyButton(value, label) {
  return `<button class="btn btn--sm btn--ghost" type="button" data-action="copy" data-copy="${esc(value)}" data-label="${esc(label || T("Copier", "Copy"))}">
    <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V6a1 1 0 0 1 1-1h9"/></svg>
    ${esc(label || T("Copier", "Copy"))}
  </button>`;
}

function codeBlock(lines) {
  const list = Array.isArray(lines) ? lines : [lines];
  return `<pre class="code-block">${list
    .map((line) => `<span class="prompt">$</span> ${esc(line)}`)
    .join("\n")}</pre>`;
}

function page(ctx, { title, lead, actions = "", body }) {
  return `<div class="page">
    <header class="page__header">
      <div>
        <h1 class="page__title">${esc(title)}</h1>
        ${lead ? `<p class="page__lead">${esc(lead)}</p>` : ""}
      </div>
      <div class="page__actions">${actions}</div>
    </header>
    ${body}
  </div>`;
}

function errorNote(ctx, domain, label) {
  const error = failed(ctx, domain);
  if (!error) return "";
  const detail = error.detail || error.message || error.code || "";
  return `<div class="alert alert--bad" role="alert">
    <div class="alert__body">
      <div class="alert__title">${esc(label)} ${T("indisponible", "unavailable")}</div>
      <div class="alert__text"><span class="mono">${esc(error.code || "error")}</span>${detail ? ` — ${esc(detail)}` : ""}</div>
    </div>
  </div>`;
}

function staleBanner(ctx) {
  if (ctx.online) return "";
  const error = ctx.errors.status || ctx.errors.diagnostics;
  const detail = error && (error.detail || error.message || error.code);
  return `<div class="banner" data-state="error" role="alert">
    <span>${T("Gateway injoignable", "Gateway unreachable")}${detail ? ` — ${esc(detail)}` : ""}.</span>
    <span class="banner__action"><button class="btn btn--sm" type="button" data-action="refresh">${T("Réessayer", "Retry")}</button></span>
  </div>`;
}

function stat(label, value, unit = "", hint = "") {
  return `<div class="card stat">
    <span class="stat__label">${esc(label)}</span>
    <span class="stat__value">${value}${unit ? `<span class="stat__unit">${esc(unit)}</span>` : ""}</span>
    ${hint ? `<span class="stat__hint">${esc(hint)}</span>` : ""}
  </div>`;
}

function meter({ label, value, max, textValue, hint }) {
  const known = finite(value) && finite(max) && max > 0;
  const ratio = known ? Math.max(0, Math.min(100, (value / max) * 100)) : 0;
  const tone = !known ? "unknown" : ratio >= 85 ? "warn" : "ok";
  return `<div class="meter">
    <div class="meter__head">
      <span class="meter__name">${esc(label)}</span>
      <span class="meter__value">${esc(textValue)}</span>
    </div>
    <div class="meter__track" role="img" aria-label="${esc(label)} : ${esc(textValue)}">
      <div class="meter__fill meter__fill--${tone}" style="width:${known ? ratio.toFixed(1) : 100}%"></div>
    </div>
    ${hint ? `<div class="meter__legend"><span>${esc(hint)}</span></div>` : ""}
  </div>`;
}

function empty(title, message, action = "") {
  return `<div class="empty">
    <div class="empty__icon" aria-hidden="true"><svg viewBox="0 0 24 24" width="26" height="26" fill="none" stroke="currentColor" stroke-width="1.4"><circle cx="12" cy="12" r="9"/><path d="M8.5 12h7"/></svg></div>
    <div class="empty__title">${esc(title)}</div>
    <div class="empty__text">${esc(message)}</div>
    ${action ? `<div class="empty__action">${action}</div>` : ""}
  </div>`;
}

/* ── Services : métadonnées et état réel ───────────────────────── */

const ICONS = {
  msg: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M4 5h16v11H8l-4 4z"/><path d="M8 9h8M8 12h5"/></svg>',
  drive: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M4 7.5 12 3l8 4.5v9L12 21l-8-4.5z"/><path d="M4 7.5 12 12l8-4.5M12 12v9"/></svg>',
  hide: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6z"/><circle cx="12" cy="12" r="2.4"/></svg>',
  petals: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><circle cx="12" cy="12" r="3"/><path d="M12 3a4 4 0 0 1 0 6M12 21a4 4 0 0 1 0-6M3 12a4 4 0 0 1 6 0M21 12a4 4 0 0 1-6 0"/></svg>',
  serverless: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M13 2 4 14h6l-1 8 9-12h-6z"/></svg>',
  mesh: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><circle cx="12" cy="12" r="2"/><circle cx="5" cy="5" r="1.6"/><circle cx="19" cy="5" r="1.6"/><circle cx="5" cy="19" r="1.6"/><circle cx="19" cy="19" r="1.6"/><path d="m6.2 6.2 4 4M17.8 6.2l-4 4M6.2 17.8l4-4M17.8 17.8l-4-4"/></svg>',
  compute: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3"/></svg>',
  gateway: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="3" y="4" width="18" height="6" rx="1.5"/><rect x="3" y="14" width="18" height="6" rx="1.5"/><path d="M7 7h.01M7 17h.01"/></svg>',
};

const SERVICES = [
  {
    id: "msg",
    name: { fr: "Messages", en: "Messages" },
    desc: {
      fr: "Messages chiffrés de bout en bout, fragmentés et éphémères. Le relais route des octets opaques ; aucun fragment ne survit à la session.",
      en: "End-to-end encrypted, fragmented, ephemeral messages. The relay routes opaque bytes; no fragment outlives the session.",
    },
    privacy: {
      fr: "ML-KEM-1024 + AES-256-GCM + Shamir 4-sur-7. Le relais voit l'IP source et les identifiants de routage — pas le contenu. Aucun stockage hors ligne implicite.",
      en: "ML-KEM-1024 + AES-256-GCM + Shamir 4-of-7. The relay sees the source IP and routing ids — not the content. No implicit offline storage.",
    },
    use: {
      fr: [
        "polygone envoyer --via 127.0.0.1:7000 --a <node_id> \"message\"",
        "polygone ecouter --relay 127.0.0.1:7000",
      ],
      en: [
        "polygone envoyer --via 127.0.0.1:7000 --a <node_id> \"message\"",
        "polygone ecouter --relay 127.0.0.1:7000",
      ],
    },
    limits: {
      fr: [
        "Le Portal n'envoie pas encore de message : l'envoi reste en CLI.",
        "Pas de file d'attente hors ligne : un destinataire absent perd les fragments.",
        "La messagerie exige un relais joignable et un pair appairé.",
      ],
      en: [
        "The Portal cannot send messages yet: sending remains CLI-only.",
        "No offline queue: an absent recipient loses the fragments.",
        "Messaging requires a reachable relay and a paired peer.",
      ],
    },
  },
  {
    id: "drive",
    name: { fr: "Drive", en: "Drive" },
    desc: {
      fr: "Transfert de fichiers chiffré par fragments. Le fichier traverse le relais sans y être lisible ; le destinataire le reconstruit.",
      en: "Fragmented encrypted file transfer. The file crosses the relay unreadable; the recipient reconstructs it.",
    },
    privacy: {
      fr: "Le contenu du fichier est chiffré avant fragmentation. Le relais ne voit ni le nom, ni le type, ni le contenu. Intégrité vérifiée par BLAKE3.",
      en: "File content is encrypted before fragmentation. The relay sees neither name, type, nor content. Integrity is checked with BLAKE3.",
    },
    use: {
      fr: [
        "polygone envoyer --via 127.0.0.1:7000 --a <node_id> --fichier ./document.pdf",
        "polygone ecouter --relay 127.0.0.1:7000",
      ],
      en: [
        "polygone envoyer --via 127.0.0.1:7000 --a <node_id> --fichier ./document.pdf",
        "polygone ecouter --relay 127.0.0.1:7000",
      ],
    },
    limits: {
      fr: [
        "Le transfert de fichiers existe en CLI ; le Portal ne téléverse pas encore de fichier.",
        "Pas de réplication distribuée ni de quota par compte : aucune promesse de stockage permanent.",
        "Un destinataire hors ligne ne reçoit rien.",
      ],
      en: [
        "File transfer exists in the CLI; the Portal cannot upload a file yet.",
        "No distributed replication or per-account quota: no permanent-storage promise.",
        "An offline recipient receives nothing.",
      ],
    },
  },
  {
    id: "hide",
    name: { fr: "Hide", en: "Hide" },
    desc: {
      fr: "Proxy SOCKS5 local qui fait sortir le trafic par un nœud de sortie, à travers le relais aveugle.",
      en: "Local SOCKS5 proxy that routes traffic through an exit node, across the blind relay.",
    },
    privacy: {
      fr: "La destination est chiffrée pour le nœud de sortie ; le relais ne la lit pas. Le nœud de sortie voit le trafic sortant. Ce n'est pas un réseau multi-hop anonyme.",
      en: "The destination is encrypted for the exit node; the relay cannot read it. The exit node sees the outbound traffic. This is not a multi-hop anonymity network.",
    },
    use: {
      fr: [
        "polygone hide --via 127.0.0.1:7000 --sortie <node_id> --dest <kem_pk> --ecoute 127.0.0.1:9050",
        "# puis configurez un client SOCKS5 sur 127.0.0.1:9050",
      ],
      en: [
        "polygone hide --via 127.0.0.1:7000 --sortie <node_id> --dest <kem_pk> --ecoute 127.0.0.1:9050",
        "# then point a SOCKS5 client at 127.0.0.1:9050",
      ],
    },
    limits: {
      fr: [
        "Un seul saut réel. Le mode multi-hop n'est pas branché.",
        "Le nœud de sortie voit la destination finale et l'IP source du trafic.",
        "Aucun anonymat promis : le modèle de menace est celui d'un proxy chiffré.",
      ],
      en: [
        "One real hop. Multi-hop mode is not wired.",
        "The exit node sees the final destination and the traffic's source IP.",
        "No anonymity promise: the threat model is an encrypted proxy.",
      ],
    },
  },
  {
    id: "petals",
    name: { fr: "Petals · IA locale", en: "Petals · Local AI" },
    desc: {
      fr: "Inférence locale via Ollama. Les modèles restent sur la machine ; aucun fournisseur cloud n'est requis.",
      en: "Local inference through Ollama. Models stay on the machine; no cloud provider is required.",
    },
    privacy: {
      fr: "Les requêtes vont à Ollama sur la boucle locale. Aucune clé d'API, aucun crédit, aucun quota externe. L'inférence distribuée n'est pas branchée.",
      en: "Requests go to Ollama over loopback. No API key, credits, or external quota. Distributed inference is not wired.",
    },
    use: {
      fr: [
        "ollama serve",
        "ollama list",
        "polygone petals",
      ],
      en: [
        "ollama serve",
        "ollama list",
        "polygone petals",
      ],
    },
    limits: {
      fr: [
        "Ollama doit être installé et démarré séparément.",
        "La liste des modèles n'est pas exposée par la gateway : le Portal ne peut pas l'afficher ici.",
        "L'inférence distribuée (poids partagés) n'est pas implémentée.",
      ],
      en: [
        "Ollama must be installed and started separately.",
        "The model list is not exposed by the gateway: the Portal cannot show it here.",
        "Distributed inference (shared weights) is not implemented.",
      ],
    },
  },
  {
    id: "serverless",
    name: { fr: "Serverless", en: "Serverless" },
    desc: {
      fr: "Exécution déterministe en quorum : plusieurs nœuds doivent produire le même résultat.",
      en: "Deterministic quorum execution: several nodes must produce the same result.",
    },
    privacy: {
      fr: "Le payload est découpé et distribué ; le quorum compare des résultats. La sélection et le dispatch réel sur le relais ne sont pas encore branchés.",
      en: "The payload is split and distributed; the quorum compares results. Real selection and relay dispatch are not wired yet.",
    },
    use: {
      fr: [
        "polygone serverless --commande \"echo ok\" --seuil 4 --parts 7",
      ],
      en: [
        "polygone serverless --commande \"echo ok\" --seuil 4 --parts 7",
      ],
    },
    limits: {
      fr: [
        "État déclaré : partiel. Le calcul distribué de bout en bout n'est pas prouvé.",
        "Un test local ne prouve pas une exécution sur des nœuds distincts.",
        "Aucune route HTTP dédiée : l'usage reste CLI.",
      ],
      en: [
        "Declared state: partial. End-to-end distributed computation is not proven.",
        "A local test does not prove execution on distinct nodes.",
        "No dedicated HTTP route: usage remains CLI-only.",
      ],
    },
  },
  {
    id: "mesh",
    name: { fr: "Réseau · Mesh", en: "Network · Mesh" },
    desc: {
      fr: "Découverte LAN des nœuds qui s'annoncent, sur les interfaces explicitement autorisées.",
      en: "LAN discovery of announcing nodes, on explicitly allowed interfaces.",
    },
    privacy: {
      fr: "Les annonces sont des datagrammes JSON non authentifiés sur le port 7642. Loopback, link-local, VPN et conteneurs sont exclus par défaut.",
      en: "Announcements are unauthenticated JSON datagrams on port 7642. Loopback, link-local, VPN, and containers are excluded by default.",
    },
    use: {
      fr: [
        "polygone voisins --duree 5",
        "polygone annoncer --relay 127.0.0.1:7000",
      ],
      en: [
        "polygone voisins --duree 5",
        "polygone annoncer --relay 127.0.0.1:7000",
      ],
    },
    limits: {
      fr: [
        "La gateway n'expose pas la table de découverte LAN : le Portal montre les pairs appairés, pas les voisins mesh.",
        "Pas de Bluetooth ni de Wi-Fi Direct : non prouvés par le code.",
        "Une annonce mesh n'est pas une relation de confiance.",
      ],
      en: [
        "The gateway does not expose the LAN discovery table: the Portal shows paired peers, not mesh neighbours.",
        "No Bluetooth or Wi-Fi Direct: not proven by the code.",
        "A mesh announcement is not a trust relationship.",
      ],
    },
  },
  {
    id: "compute",
    name: { fr: "Compute", en: "Compute" },
    desc: {
      fr: "Réservation de CPU, RAM, GPU et stockage, puis exécution de tâches bornées ; la signature ML-DSA-65 dépend de l'exécuteur attaché.",
      en: "CPU, RAM, GPU, and storage reservation, then bounded task execution; ML-DSA-65 signing depends on the attached executor.",
    },
    privacy: {
      fr: "Les tâches locales refusent réseau et écriture disque pour echo/blake3. Les jobs batch exposent une sortie dont la gateway recalcule le BLAKE3 ; la signature ML-DSA-65 n'existe que pour les tâches avec exécuteur attaché.",
      en: "Local tasks refuse network and disk writes for echo/blake3. Batch jobs expose an output whose BLAKE3 hash is recomputed by the gateway; ML-DSA-65 signing only exists for tasks with an attached executor.",
    },
    use: {
      fr: [
        "polygone compute --duree 3",
        "polygone compute --emprunter <node_id> --via 127.0.0.1:7000",
        "# ou créez une tâche echo/blake3 dans l'onglet Compute du Portal",
      ],
      en: [
        "polygone compute --duree 3",
        "polygone compute --emprunter <node_id> --via 127.0.0.1:7000",
        "# or create an echo/blake3 task in the Portal's Compute view",
      ],
    },
    limits: {
      fr: [
        "Les limites du palier sont des plafonds de partage : l'OS n'est pas garant tant que `enforced` vaut 0.",
        "L'exécution distribuée exige un pair appairé et un relais ; elle n'est pas prouvée par un test local.",
        "Le quorum multi-producteur reste différé.",
      ],
      en: [
        "Tier limits are sharing caps: the OS is not enforcing them while `enforced` is 0.",
        "Distributed execution requires a paired peer and a relay; a local test does not prove it.",
        "Multi-producer quorum remains deferred.",
      ],
    },
  },
  {
    id: "gateway",
    name: { fr: "Gateway · API · SDK", en: "Gateway · API · SDK" },
    desc: {
      fr: "L'API HTTP locale qui alimente ce Portal, le site et les clients externes.",
      en: "The local HTTP API that feeds this Portal, the site, and external clients.",
    },
    privacy: {
      fr: "Loopback par défaut, sans TLS ni authentification de lecture ; une écoute non locale exige POLYGONE_GATEWAY_TOKEN (32 caractères minimum) et reste sans TLS. Les écritures d'appairage exigent une signature ML-DSA-65.",
      en: "Loopback by default, without TLS or read authentication; non-local listening requires POLYGONE_GATEWAY_TOKEN (at least 32 characters) and still has no TLS. Pairing writes require an ML-DSA-65 signature.",
    },
    use: {
      fr: [
        "polygone-gateway --site-dir ./web",
        "curl http://127.0.0.1:8088/api/v1/diagnostics",
      ],
      en: [
        "polygone-gateway --site-dir ./web",
        "curl http://127.0.0.1:8088/api/v1/diagnostics",
      ],
    },
    limits: {
      fr: [
        "Ne pas exposer la gateway sur Internet en l'état.",
        "CORS est permissif en lecture : un processus local peut lire le trafic.",
        "Les écritures d'identité restent en CLI.",
      ],
      en: [
        "Do not expose the gateway to the Internet as-is.",
        "CORS is permissive for reads: a local process can read the traffic.",
        "Identity writes remain CLI-only.",
      ],
    },
  },
];

function serviceMeta(id) {
  return SERVICES.find((service) => service.id === id) || null;
}

function serviceState(ctx, id) {
  if (id === "gateway") {
    return { state: ctx.online ? "live" : "unknown", since: null, source: "portal" };
  }
  if (id === "mesh") {
    return {
      state: ctx.online ? "partial" : "unknown",
      since: null,
      source: "portal",
    };
  }
  if (id === "compute") {
    const tasks = val(ctx, "tasks");
    if (!tasks) return { state: "unknown", since: null, source: "tasks" };
    return {
      state: tasks.executor_attached === true ? "live" : "partial",
      since: null,
      source: "tasks",
    };
  }
  const table = val(ctx, "services");
  const declared = table && Array.isArray(table.services)
    ? table.services.find((entry) => entry.name === id)
    : null;
  return declared
    ? { state: declared.state, since: declared.since, source: "gateway" }
    : { state: "unknown", since: null, source: "gateway" };
}

/* ── Accueil ───────────────────────────────────────────────────── */

function alerts(ctx) {
  const list = [];
  const identity = val(ctx, "identity");
  const daemon = val(ctx, "daemon");
  const nodes = val(ctx, "nodes");
  const resources = val(ctx, "resources");
  const settings = val(ctx, "settings");
  const events = val(ctx, "events");

  if (!ctx.online) {
    list.push({
      tone: "bad",
      title: T("La gateway locale ne répond pas", "The local gateway is not responding"),
      text: T(
        "Le Portal ne peut rien mesurer sans elle. Aucune valeur n'est inventée.",
        "The Portal cannot measure anything without it. No value is invented.",
      ),
      actions: `<button class="btn btn--sm" type="button" data-action="refresh">${T("Réessayer", "Retry")}</button>${copyButton("polygone-gateway --site-dir ./web", T("Copier la commande", "Copy command"))}`,
    });
  }

  if (failed(ctx, "identity") && ctx.errors.identity.code === "identity_absent") {
    list.push({
      tone: "warn",
      title: T("Aucune identité locale", "No local identity"),
      text: T(
        "Lancer polygone une fois crée l'identité dans ~/.polygone. Elle ne quitte jamais la machine.",
        "Running polygone once creates the identity in ~/.polygone. It never leaves the machine.",
      ),
      actions: copyButton("polygone", T("Copier la commande", "Copy command")),
    });
  }

  if (failed(ctx, "daemon")) {
    list.push({
      tone: "warn",
      title: T("Daemon absent ou injoignable", "Daemon absent or unreachable"),
      text: T(
        "Les ressources, réservations et refus ne peuvent pas être lus. Démarrer polygoned.",
        "Resources, reservations, and refusals cannot be read. Start polygoned.",
      ),
      actions: copyButton("polygoned", T("Copier la commande", "Copy command")),
    });
  }

  if (nodes && Array.isArray(nodes.nodes) && nodes.nodes.length === 0) {
    list.push({
      tone: "info",
      title: T("Aucun appareil appairé", "No paired device"),
      text: T(
        "Un pair appairé est nécessaire pour envoyer un message, révoquer une confiance ou emprunter du calcul.",
        "A paired peer is required to send a message, revoke trust, or borrow compute.",
      ),
      actions: `<a class="btn btn--sm" href="#/network">${T("Voir le réseau", "Open network")}</a>`,
    });
  }

  if (resources && resources.shrinking === true) {
    list.push({
      tone: "warn",
      title: T("Retrait de ressources en cours", "Resource withdrawal in progress"),
      text: T(
        "Le daemon refuse les nouvelles allocations pendant le retrait.",
        "The daemon refuses new allocations during withdrawal.",
      ),
    });
  }

  if (settings && settings.source === "defaults") {
    list.push({
      tone: "info",
      title: T("Configuration par défaut", "Default configuration"),
      text: T(
        "Aucun fichier daemon.toml n'existe encore. Les limites affichées sont celles que le daemon appliquerait.",
        "No daemon.toml exists yet. Displayed limits are the ones the daemon would apply.",
      ),
      actions: `<a class="btn btn--sm" href="#/settings">${T("Configurer", "Configure")}</a>`,
    });
  }

  if (events && events.gap === true) {
    list.push({
      tone: "warn",
      title: T("Historique incomplet", "Incomplete history"),
      text: T(
        "Des événements ont été évincés du tampon borné. Le nombre exact est affiché dans Activité.",
        "Events were evicted from the bounded buffer. The exact count is shown in Activity.",
      ),
      actions: `<a class="btn btn--sm" href="#/activity">${T("Voir l'activité", "Open activity")}</a>`,
    });
  }

  return list;
}

function renderAlerts(ctx) {
  const list = alerts(ctx);
  if (!list.length) {
    return `<div class="card" style="display:flex;align-items:center;gap:10px">
      ${chip("ok", T("Aucune alerte", "No alerts"))}
      <span class="small muted">${T(
        "Tout ce que la gateway expose est joignable. Cela ne prouve pas les domaines qu'elle n'expose pas.",
        "Everything the gateway exposes is reachable. This does not prove domains it does not expose.",
      )}</span>
    </div>`;
  }
  return list
    .map(
      (alert) => `<div class="alert alert--${alert.tone}">
        <div class="alert__body">
          <div class="alert__title">${esc(alert.title)}</div>
          <div class="alert__text">${esc(alert.text)}</div>
          ${alert.actions ? `<div class="alert__actions">${alert.actions}</div>` : ""}
        </div>
      </div>`,
    )
    .join("");
}

function renderResourcesCard(ctx) {
  const res = val(ctx, "resources");
  if (!res) {
    return `<div class="card">
      <div class="card__head"><span class="card__title">${T("Ressources mesurées", "Measured resources")}</span>${chip("unknown", T("Non mesuré", "Unmeasured"))}</div>
      <p class="small muted">${T("Le daemon local ne répond pas : aucune ressource n'est affichée.", "The local daemon is not responding: no resource is shown.")}</p>
      ${copyButton("polygoned", T("Démarrer le daemon", "Start the daemon"))}
    </div>`;
  }

  const ram = res.ram_capacity || {};
  const storage = res.storage_capacity || {};
  const enforcedRam = finite(ram.enforced) ? ram.enforced : null;
  const enforcedStorage = finite(storage.enforced) ? storage.enforced : null;
  const gpu = finite(res.gpu_free_vram_mb) ? res.gpu_free_vram_mb : null;

  return `<div class="card">
    <div class="card__head">
      <span class="card__title">${T("Ressources mesurées", "Measured resources")}</span>
      <span class="card__actions">${res.shrinking === true ? chip("warn", T("Retrait en cours", "Withdrawing")) : res.shrinking === false ? chip("ok", T("Stable", "Stable")) : chip("unknown", T("État inconnu", "Unknown state"))}</span>
    </div>
    <div class="grid" style="gap:14px">
      ${meter({
        label: T("CPU", "CPU"),
        value: finite(res.max_cpu_percent) ? res.max_cpu_percent : null,
        max: 100,
        textValue: finite(res.cpu_cores) ? `${res.cpu_cores} ${T("cœurs", "cores")} · ${percent(res.max_cpu_percent)}` : DASH,
        hint: T("Le palier autorise ce pourcentage, pas une utilisation mesurée.", "The tier allows this percentage; it is not measured utilisation."),
      })}
      ${meter({
        label: T("RAM réservable", "Reservable RAM"),
        value: finite(ram.reservable) ? ram.reservable : null,
        max: finite(ram.measured) ? ram.measured : null,
        textValue: finite(ram.reservable) && finite(ram.measured) ? `${bytes(ram.reservable)} / ${bytes(ram.measured)}` : DASH,
        hint: enforcedRam === 0 ? T("Aucun quota OS posé (enforced = 0) : plafond auto-imposé.", "No OS quota set (enforced = 0): self-imposed cap.") : "",
      })}
      ${meter({
        label: T("Stockage réservable", "Reservable storage"),
        value: finite(storage.reservable) ? storage.reservable : null,
        max: finite(storage.measured) ? storage.measured : null,
        textValue: finite(storage.reservable) && finite(storage.measured) ? `${bytes(storage.reservable)} / ${bytes(storage.measured)}` : DASH,
        hint: enforcedStorage === 0 ? T("Aucun quota OS posé (enforced = 0).", "No OS quota set (enforced = 0).") : "",
      })}
      ${meter({
        label: T("Bande passante", "Bandwidth"),
        value: finite(res.max_bandwidth_percent) ? res.max_bandwidth_percent : null,
        max: 100,
        textValue: finite(res.bandwidth_mbps) ? `${mbps(res.bandwidth_mbps)} · ${percent(res.max_bandwidth_percent)}` : DASH,
        hint: T("Débit mesuré par le daemon ; le plafond est un engagement du palier.", "Throughput measured by the daemon; the cap is a tier commitment."),
      })}
      <div class="meter__head" style="margin-top:2px">
        <span class="meter__name">${T("GPU", "GPU")}</span>
        <span class="meter__value">${gpu === null ? DASH : `${gpu} Mio ${T("libres", "free")}`}</span>
      </div>
      <div class="meter__legend">
        <span>${T("Uptime daemon", "Daemon uptime")} : ${uptime(res.uptime_secs)}</span>
        <span>${T("Palier", "Tier")} : ${esc(res.tier || DASH)}</span>
        <span>seq ${finite(res.seq) ? res.seq : DASH}</span>
      </div>
    </div>
  </div>`;
}

function renderReservations(ctx) {
  const usage = val(ctx, "usage");
  if (!usage) {
    return `<div class="card">
      <div class="card__head"><span class="card__title">${T("Réservations actives", "Active reservations")}</span>${chip("unknown", T("Non mesuré", "Unmeasured"))}</div>
      <p class="small muted">${T("Le ledger du daemon n'est pas lisible. Ce n'est pas un ledger vide.", "The daemon ledger cannot be read. This is not an empty ledger.")}</p>
    </div>`;
  }
  const grants = Array.isArray(usage.grants) ? usage.grants : [];
  const rows = grants
    .map(
      (grant) => `<tr>
        <td class="mono">${esc(fingerprint(grant.allocation_id, 10, 6))}</td>
        <td class="num">${finite(grant.cores) ? grant.cores : DASH}</td>
        <td class="num">${bytes(grant.ram_bytes)}</td>
        <td class="num">${bytes(grant.storage_bytes)}</td>
        <td>${grant.expires_at ? dateTime(grant.expires_at) : T("sans échéance", "no deadline")}</td>
      </tr>`,
    )
    .join("");
  return `<div class="card card--flush">
    <div class="card__head" style="padding:16px 16px 0;margin-bottom:8px">
      <span class="card__title">${T("Réservations actives", "Active reservations")}</span>
      <span class="card__actions small faint">${T("instantané, pas un historique", "snapshot, not history")}</span>
    </div>
    ${
      grants.length
        ? `<div class="table-wrap" style="border:0;border-top:1px solid var(--border);border-radius:0">
            <table class="table">
              <thead><tr><th>${T("Allocation", "Allocation")}</th><th class="num">${T("Cœurs", "Cores")}</th><th class="num">RAM</th><th class="num">${T("Stockage", "Storage")}</th><th>${T("Échéance", "Expiry")}</th></tr></thead>
              <tbody>${rows}</tbody>
            </table>
          </div>`
        : empty(
            T("Aucune réservation active", "No active reservation"),
            T(
              "Le ledger est joignable et vide : aucun client ne détient de bail en ce moment.",
              "The ledger is reachable and empty: no client currently holds a lease.",
            ),
          )
    }
    <div class="meter__legend" style="padding:12px 16px">
      <span>${T("RAM réservée", "Reserved RAM")} : ${bytes(usage.reserved_ram_bytes)}</span>
      <span>${T("Cœurs réservés", "Reserved cores")} : ${finite(usage.reserved_cpu_cores) ? usage.reserved_cpu_cores : DASH}</span>
      <span>${T("Stockage réservé", "Reserved storage")} : ${bytes(usage.reserved_storage_bytes)}</span>
    </div>
  </div>`;
}

function renderServicesCompact(ctx) {
  const rows = ["msg", "drive", "hide", "petals", "serverless"].map((id) => {
    const meta = serviceMeta(id);
    const state = serviceState(ctx, id);
    return `<li class="list__item">
      <span class="service-card__icon" aria-hidden="true">${ICONS[id]}</span>
      <span class="list__main">
        <span class="list__title">${text(meta.name)}</span>
        <span class="list__meta">${T("état déclaré par la gateway", "state declared by the gateway")}</span>
      </span>
      <span class="list__side">${stateChip(state.state)}</span>
    </li>`;
  });
  return `<div class="card card--flush">
    <div class="card__head" style="padding:16px 16px 0;margin-bottom:8px">
      <span class="card__title">${T("Services", "Services")}</span>
      <a class="card__actions small" href="#/services">${T("Tout voir", "See all")}</a>
    </div>
    <ul class="list" style="border:0;border-top:1px solid var(--border);border-radius:0">${rows.join("")}</ul>
  </div>`;
}

const EVENT_META = {
  gateway_up: ["ok", { fr: "Gateway démarrée", en: "Gateway started" }],
  daemon_up: ["ok", { fr: "Daemon joignable", en: "Daemon reachable" }],
  daemon_absent: ["bad", { fr: "Daemon absent", en: "Daemon absent" }],
  pair_request: ["info", { fr: "Demande d'appairage", en: "Pairing request" }],
  pair_accepted: ["ok", { fr: "Appareil appairé", en: "Device paired" }],
  node_seen: ["info", { fr: "Nœud vu", en: "Node seen" }],
  node_revoked: ["warn", { fr: "Nœud révoqué", en: "Node revoked" }],
  ping_issued: ["info", { fr: "Mesure de latence demandée", en: "Latency measurement requested" }],
  rtt_measured: ["ok", { fr: "Latence mesurée", en: "Latency measured" }],
  resources: ["info", { fr: "Ressources mises à jour", en: "Resources updated" }],
  task_created: ["info", { fr: "Tâche créée", en: "Task created" }],
  task_cancelled: ["warn", { fr: "Tâche annulée", en: "Task cancelled" }],
  task_resumed: ["info", { fr: "Tâche reprise", en: "Task resumed" }],
  task_expired: ["warn", { fr: "Tâche expirée", en: "Task expired" }],
  settings_updated: ["ok", { fr: "Réglages mis à jour", en: "Settings updated" }],
};

function eventData(event) {
  const data = event.data || {};
  const parts = [];
  if (data.device_name) parts.push(`appareil ${data.device_name}`);
  if (data.node_id) parts.push(`nœud ${fingerprint(data.node_id, 10, 6)}`);
  if (data.id) parts.push(`tâche ${fingerprint(data.id, 10, 6)}`);
  if (data.state) parts.push(`état ${data.state}`);
  if (data.tier) parts.push(`palier ${data.tier}`);
  if (data.seq !== undefined) parts.push(`seq ${data.seq}`);
  if (data.address) parts.push(data.address);
  if (data.socket) parts.push(data.socket);
  if (data.version) parts.push(`v${data.version}`);
  return parts.join(" · ");
}

function eventTone(event) {
  const meta = EVENT_META[event.kind];
  return meta ? meta[0] : "info";
}

function eventLabel(event) {
  const meta = EVENT_META[event.kind];
  return meta ? pick(meta[1]) : event.kind;
}

function renderEvents(ctx, { limit = 8, kinds = null, title = null } = {}) {
  const pageData = val(ctx, "events");
  if (!pageData) {
    return `<div class="card">
      <div class="card__head"><span class="card__title">${esc(title || T("Activité récente", "Recent activity"))}</span>${chip("unknown", T("Non mesuré", "Unmeasured"))}</div>
      <p class="small muted">${T("Le flux d'événements n'est pas lisible.", "The event stream cannot be read.")}</p>
    </div>`;
  }
  const events = (Array.isArray(pageData.events) ? pageData.events : [])
    .filter((event) => !kinds || kinds.includes(event.kind))
    .slice(-limit)
    .reverse();
  return `<div class="card">
    <div class="card__head">
      <span class="card__title">${esc(title || T("Activité récente", "Recent activity"))}</span>
      <span class="card__actions"><a class="small" href="#/activity">${T("Tout voir", "See all")}</a></span>
    </div>
    ${
      events.length
        ? `<div class="timeline">${events
            .map(
              (event) => `<div class="event" data-tone="${eventTone(event)}">
                <div class="event__head">
                  <span class="event__kind">${esc(eventLabel(event))}</span>
                  <span class="event__time">${esc(clock(event.at))} · ${esc(ago(event.at))}</span>
                </div>
                ${eventData(event) ? `<div class="event__body">${esc(eventData(event))}</div>` : ""}
              </div>`,
            )
            .join("")}</div>`
        : empty(
            T("Aucun événement", "No event"),
            T(
              "Le flux est joignable et vide. Il ne conserve que les transitions réellement émises depuis le démarrage de la gateway.",
              "The stream is reachable and empty. It only holds transitions actually emitted since the gateway started.",
            ),
          )
    }
    ${pageData.gap ? `<p class="small faint" style="margin-top:10px">${T("Perte signalée : certains événements ont été évincés.", "Loss reported: some events were evicted.")}</p>` : ""}
  </div>`;
}

export function renderHome(ctx) {
  const identity = val(ctx, "identity");
  const daemon = val(ctx, "daemon");
  const nodes = val(ctx, "nodes");
  const services = val(ctx, "services");
  const status = val(ctx, "status");
  const live = services && Array.isArray(services.services)
    ? services.services.filter((entry) => entry.state === "live").length
    : null;
  const pseudo = identity && identity.pseudo ? identity.pseudo : T("Nœud local", "Local node");

  const body = `${staleBanner(ctx)}
    ${renderAlerts(ctx)}

    <div class="grid grid--4" style="margin-top:16px">
      ${stat(
        T("Nœuds actifs", "Active nodes"),
        nodes && finite(nodes.active) ? nodes.active : DASH,
        "",
        nodes && finite(nodes.count) ? `${nodes.count} ${T("appairés", "paired")}` : T("non mesuré", "unmeasured"),
      )}
      ${stat(
        T("Identité", "Identity"),
        identity && identity.node_id ? esc(fingerprint(identity.node_id, 8, 4)) : DASH,
        "",
        identity && identity.pseudo ? identity.pseudo : T("aucune identité locale", "no local identity"),
      )}
      ${stat(
        T("Daemon", "Daemon"),
        daemon && daemon.daemon_version ? `v${esc(daemon.daemon_version)}` : DASH,
        "",
        daemon ? `protocole ${daemon.protocol_version ?? DASH}` : T("non joignable", "unreachable"),
      )}
      ${stat(
        T("Services disponibles", "Available services"),
        live === null ? DASH : live,
        live === null ? "" : `/ ${services.services.length}`,
        T("état déclaré, pas une preuve d'usage", "declared state, not proof of use"),
      )}
    </div>

    <div class="grid grid--2" style="margin-top:14px">
      <div class="card">
        <div class="card__head">
          <span class="card__title">${T("Ce nœud", "This node")}</span>
          <span class="card__actions">${ctx.online ? chip("ok", T("Gateway joignable", "Gateway reachable")) : chip("bad", T("Gateway injoignable", "Gateway unreachable"))}</span>
        </div>
        <dl class="kv">
          <dt>${T("Pseudo", "Pseudo")}</dt><dd>${esc(identity && identity.pseudo ? identity.pseudo : DASH)}</dd>
          <dt>Node ID</dt><dd class="mono" title="${esc(identity && identity.node_id ? identity.node_id : "")}">${esc(identity && identity.node_id ? fingerprint(identity.node_id, 14, 8) : DASH)}</dd>
          <dt>${T("Pairs appairés", "Paired peers")}</dt><dd>${nodes && finite(nodes.count) ? nodes.count : DASH}</dd>
          <dt>${T("Latence médiane", "Median latency")}</dt><dd>${status && status.latency_ms_median != null ? `${status.latency_ms_median} ms` : T("aucune mesure", "no measurement")}</dd>
          <dt>${T("Uptime gateway", "Gateway uptime")}</dt><dd>${status ? uptime(status.uptime_seconds) : DASH}</dd>
          <dt>${T("Palier", "Tier")}</dt><dd>${esc(daemon && daemon.tier ? daemon.tier : DASH)}</dd>
        </dl>
        <div class="form-actions">
          <a class="btn btn--sm" href="#/network">${T("Gérer les appareils", "Manage devices")}</a>
          <a class="btn btn--sm btn--ghost" href="#/settings">${T("Paramètres", "Settings")}</a>
        </div>
      </div>

      ${renderResourcesCard(ctx)}
    </div>

    <div class="grid grid--2" style="margin-top:14px">
      ${renderReservations(ctx)}
      ${renderServicesCompact(ctx)}
    </div>

    <div class="section">
      ${renderEvents(ctx, { limit: 6, title: T("Activité récente", "Recent activity") })}
    </div>`;

  return page(ctx, {
    title: `${T("Bonjour", "Hello")}, ${pseudo}`,
    lead: T(
      "Voici l'état réel de ce nœud, mesuré par la gateway et le daemon locaux. Une valeur inconnue reste inconnue.",
      "This is the real state of this node, measured by the local gateway and daemon. An unknown value stays unknown.",
    ),
    actions: `<button class="btn btn--sm" type="button" data-action="refresh">${T("Actualiser", "Refresh")}</button>`,
    body,
  });
}

/* ── Favoris ───────────────────────────────────────────────────── */

const SUGGESTIONS = [
  { kind: "page", id: "home", label: { fr: "Accueil", en: "Home" }, href: "#/home", meta: { fr: "Centre de contrôle", en: "Control centre" } },
  { kind: "page", id: "network", label: { fr: "Réseau", en: "Network" }, href: "#/network", meta: { fr: "Pairs et confiance", en: "Peers and trust" } },
  { kind: "page", id: "compute", label: { fr: "Compute", en: "Compute" }, href: "#/compute", meta: { fr: "Tâches et ressources", en: "Tasks and resources" } },
  { kind: "page", id: "activity", label: { fr: "Activité", en: "Activity" }, href: "#/activity", meta: { fr: "Événements réels", en: "Real events" } },
];

export function renderFavorites(ctx) {
  const favorites = Array.isArray(ctx.favorites) ? ctx.favorites : [];
  const cards = favorites
    .map(
      (entry) => `<div class="fav">
        <a class="fav__link" href="${esc(entry.href)}">
          <span class="service-card__icon" aria-hidden="true">${entry.kind === "service" ? ICONS[entry.id] || ICONS.gateway : ICONS.gateway}</span>
          <span>
            <span class="fav__name">${esc(entry.label)}</span>
            <span class="fav__meta">${esc(entry.kind === "service" ? T("Service", "Service") : T("Page", "Page"))}</span>
          </span>
        </a>
        <button class="icon-btn fav__remove" type="button" data-action="favorite" data-kind="${esc(entry.kind)}" data-id="${esc(entry.id)}" data-label="${esc(entry.label)}" data-href="${esc(entry.href)}" aria-pressed="true" aria-label="${T("Retirer des favoris", "Remove from favorites")}" title="${T("Retirer", "Remove")}">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>
        </button>
      </div>`,
    )
    .join("");

  const suggestions = SUGGESTIONS.filter(
    (suggestion) => !favorites.some((entry) => entry.kind === suggestion.kind && entry.id === suggestion.id),
  )
    .map(
      (suggestion) => `<div class="fav">
        <a class="fav__link" href="${suggestion.href}">
          <span class="service-card__icon" aria-hidden="true">${ICONS.gateway}</span>
          <span>
            <span class="fav__name">${text(suggestion.label)}</span>
            <span class="fav__meta">${text(suggestion.meta)}</span>
          </span>
        </a>
        <button class="icon-btn" type="button" data-action="favorite" data-kind="${suggestion.kind}" data-id="${suggestion.id}" data-label="${text(suggestion.label)}" data-href="${suggestion.href}" aria-pressed="false" aria-label="${T("Ajouter aux favoris", "Add to favorites")}" title="${T("Ajouter", "Add")}">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z"/></svg>
        </button>
      </div>`,
    )
    .join("");

  const body = `<div class="section">
    <div class="section__head"><span class="section__title">${T("Vos raccourcis", "Your shortcuts")}</span><span class="section__hint">${T("conservés dans ce navigateur uniquement", "kept in this browser only")}</span></div>
    ${favorites.length ? `<div class="fav-grid">${cards}</div>` : empty(T("Aucun favori", "No favorite"), T("Ajoutez une page ou un service avec l'étoile. Ce choix reste dans ce navigateur et n'est jamais envoyé à un serveur.", "Add a page or service with the star. The choice stays in this browser and is never sent to a server."))}
  </div>
  ${
    suggestions
      ? `<div class="section">
          <div class="section__head"><span class="section__title">${T("Suggestions", "Suggestions")}</span></div>
          <div class="fav-grid">${suggestions}</div>
        </div>`
      : ""
  }`;

  return page(ctx, {
    title: T("Favoris", "Favorites"),
    lead: T("Les pages et services que vous ouvrez le plus souvent.", "The pages and services you open most often."),
    body,
  });
}

/* ── Services ──────────────────────────────────────────────────── */

export function renderServices(ctx) {
  const cards = SERVICES.map((service) => {
    const state = serviceState(ctx, service.id);
    return `<article class="service-card">
      <div class="service-card__head">
        <span class="service-card__icon" aria-hidden="true">${ICONS[service.id]}</span>
        <span class="service-card__name">${text(service.name)}</span>
        ${star(ctx, "service", service.id, pick(service.name), `#/services/${service.id}`)}
      </div>
      <p class="service-card__desc">${text(service.desc)}</p>
      <div class="service-card__foot">
        ${stateChip(state.state)}
        <a class="btn btn--sm" href="#/services/${service.id}">${T("Ouvrir", "Open")}</a>
      </div>
    </article>`;
  }).join("");

  const body = `${errorNote(ctx, "services", T("Table des services", "Service table"))}
    <div class="service-grid">${cards}</div>
    <p class="small faint" style="margin-top:16px">${T(
      "« Partiel » est une déclaration du produit, pas une estimation du Portal. Une fonctionnalité non terminée n'est jamais présentée comme opérationnelle.",
      "“Partial” is a product declaration, not a Portal estimate. An unfinished feature is never presented as operational.",
    )}</p>`;

  return page(ctx, {
    title: T("Services", "Services"),
    lead: T("Chaque service montre son état réel, son modèle de confidentialité et ses limites connues.", "Each service shows its real state, privacy model, and known limits."),
    body,
  });
}

export function renderService(ctx, id) {
  const service = serviceMeta(id);
  if (!service) {
    return page(ctx, {
      title: T("Service inconnu", "Unknown service"),
      body: empty(T("Ce service n'existe pas", "This service does not exist"), "", `<a class="btn" href="#/services">${T("Retour aux services", "Back to services")}</a>`),
    });
  }
  const state = serviceState(ctx, id);
  const body = `${errorNote(ctx, "services", T("Table des services", "Service table"))}
    <div class="grid grid--2">
      <div class="card">
        <div class="card__head"><span class="card__title">${T("État réel", "Real state")}</span>${stateChip(state.state)}</div>
        <dl class="kv">
          <dt>${T("Source", "Source")}</dt><dd>${esc(state.source)}</dd>
          <dt>${T("Déclaré depuis", "Declared since")}</dt><dd>${esc(state.since || DASH)}</dd>
          <dt>${T("Disponibilité", "Availability")}</dt><dd>${esc(state.state === "live" ? T("binaire et tests présents", "binary and tests present") : state.state === "partial" ? T("partie du parcours manquante", "part of the flow missing") : T("non mesurée", "unmeasured"))}</dd>
        </dl>
        <p class="small muted" style="margin-top:12px">${text(service.privacy)}</p>
      </div>

      <div class="card">
        <div class="card__head"><span class="card__title">${T("Utilisation", "Usage")}</span></div>
        ${codeBlock(pick(service.use))}
        <p class="small faint" style="margin-top:10px">${T("Ces commandes sont celles du produit, pas une simulation du Portal.", "These are the product's commands, not a Portal simulation.")}</p>
      </div>
    </div>

    <div class="card" style="margin-top:14px">
      <div class="card__head"><span class="card__title">${T("Limites connues", "Known limits")}</span>${chip("warn", T("à lire", "read this"))}</div>
      <ul class="list" style="border:0">
        ${pick(service.limits)
          .map(
            (limit) => `<li class="list__item" style="padding:9px 0;background:transparent">
              <span class="list__main"><span class="list__title" style="white-space:normal">${esc(limit)}</span></span>
            </li>`,
          )
          .join("")}
      </ul>
    </div>

    <div class="form-actions">
      <a class="btn btn--ghost" href="#/services">${T("Tous les services", "All services")}</a>
      ${star(ctx, "service", id, pick(service.name), `#/services/${id}`)}
    </div>`;

  return page(ctx, {
    title: pick(service.name),
    lead: pick(service.desc),
    body,
  });
}

/* ── Paramètres ────────────────────────────────────────────────── */

function tierOptions(current) {
  const tiers = [
    ["eco", T("Sobre", "Eco")],
    ["balanced", T("Équilibré", "Balanced")],
    ["performance", T("Performance", "Performance")],
    ["max", T("Maximum", "Max")],
    ["custom", T("Personnalisé", "Custom")],
  ];
  return tiers
    .map(
      ([value, label]) =>
        `<option value="${value}" ${current === value ? "selected" : ""}>${esc(label)}</option>`,
    )
    .join("");
}

function numberField(name, label, value, hint) {
  return `<label class="field">
    <span class="field__label">${esc(label)}</span>
    <input class="input" type="number" min="0" max="100" step="1" name="${name}" value="${finite(value) ? value : 50}" data-custom-limit>
    ${hint ? `<span class="field__hint">${esc(hint)}</span>` : ""}
  </label>`;
}

export function renderSettings(ctx) {
  const settings = val(ctx, "settings");
  const config = settings && settings.config ? settings.config : {};
  const limits = config.custom_limits || {};
  const resources = val(ctx, "resources");
  const tier = typeof config.tier === "string" ? config.tier : "balanced";
  const identity = val(ctx, "identity");
  const nodes = val(ctx, "nodes");
  const isCustom = tier === "custom";
  const enforcedRam = resources && resources.ram_capacity ? resources.ram_capacity.enforced : null;

  const body = `${errorNote(ctx, "settings", T("Configuration", "Configuration"))}
    <div class="section">
      <div class="section__head"><span class="section__title">${T("Apparence et langue", "Appearance and language")}</span></div>
      <div class="card">
        <div class="form-grid">
          <label class="field">
            <span class="field__label">${T("Thème", "Theme")}</span>
            <select class="select" data-pref="theme">
              <option value="system" ${ctx.theme === "system" ? "selected" : ""}>${T("Système", "System")}</option>
              <option value="dark" ${ctx.theme === "dark" ? "selected" : ""}>${T("Sombre", "Dark")}</option>
              <option value="light" ${ctx.theme === "light" ? "selected" : ""}>${T("Clair", "Light")}</option>
            </select>
          </label>
          <label class="field">
            <span class="field__label">${T("Langue", "Language")}</span>
            <select class="select" data-pref="lang">
              <option value="fr" ${getLang() === "fr" ? "selected" : ""}>Français</option>
              <option value="en" ${getLang() === "en" ? "selected" : ""}>English</option>
            </select>
          </label>
          <label class="field">
            <span class="field__label">${T("Rafraîchissement", "Refresh")}</span>
            <select class="select" data-pref="poll">
              <option value="3000" ${ctx.pollMs === 3000 ? "selected" : ""}>3 s</option>
              <option value="5000" ${ctx.pollMs === 5000 ? "selected" : ""}>5 s</option>
              <option value="10000" ${ctx.pollMs === 10000 ? "selected" : ""}>10 s</option>
              <option value="30000" ${ctx.pollMs === 30000 ? "selected" : ""}>30 s</option>
            </select>
          </label>
          <div class="field">
            <span class="field__label">${T("Mouvement", "Motion")}</span>
            <p class="field__hint">${T("Les animations respectent prefers-reduced-motion.", "Animations respect prefers-reduced-motion.")}</p>
          </div>
        </div>
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Identité", "Identity")}</span><span class="section__hint">${T("lecture seule dans le Portal", "read-only in the Portal")}</span></div>
      <div class="card">
        ${
          identity
            ? `<dl class="kv">
                <dt>${T("Pseudo", "Pseudo")}</dt><dd>${esc(identity.pseudo)}</dd>
                <dt>Node ID</dt><dd class="mono" title="${esc(identity.node_id || "")}">${esc(identity.node_id ? fingerprint(identity.node_id, 18, 10) : DASH)}</dd>
                <dt>${T("Clé ML-DSA-65", "ML-DSA-65 key")}</dt><dd class="mono" title="${esc(identity.sign_pk_hex || "")}">${esc(fingerprint(identity.sign_pk_hex, 14, 8))}</dd>
                <dt>${T("Clé ML-KEM-1024", "ML-KEM-1024 key")}</dt><dd class="mono" title="${esc(identity.kem_pk_hex || "")}">${esc(fingerprint(identity.kem_pk_hex, 14, 8))}</dd>
                <dt>${T("Rotation", "Rotation")}</dt><dd>${identity.rotated_at_unix ? dateTime(identity.rotated_at_unix) : T("jamais", "never")}</dd>
                <dt>${T("Clés révoquées", "Revoked keys")}</dt><dd>${Array.isArray(identity.revoked_sign_pk_hex) ? identity.revoked_sign_pk_hex.length : DASH}</dd>
              </dl>
              <div class="form-actions">
                ${copyButton(identity.node_id || "", T("Copier le Node ID", "Copy Node ID"))}
                ${copyButton(identity.sign_pk_hex || "", T("Copier la clé publique", "Copy public key"))}
              </div>
              <p class="small faint" style="margin-top:10px">${T(
                "Les clés secrètes ne sont jamais envoyées au navigateur. La rotation reste en CLI :",
                "Secret keys are never sent to the browser. Rotation remains CLI-only:",
              )}</p>
              ${codeBlock(["polygone clef-tourner"])}`
            : `<p class="small muted">${T("Aucune identité publique lisible. Lancer polygone une fois.", "No readable public identity. Run polygone once.")}</p>${codeBlock(["polygone"])}`
        }
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Réseau et appairage", "Network and pairing")}</span></div>
      <div class="card">
        <dl class="kv">
          <dt>${T("Gateway", "Gateway")}</dt><dd class="mono">${esc(location.host)}</dd>
          <dt>${T("Écoute", "Binding")}</dt><dd>${T("loopback par défaut · jeton hors local", "loopback by default · token off-local")}</dd>
          <dt>${T("Pairs appairés", "Paired peers")}</dt><dd>${nodes && finite(nodes.count) ? nodes.count : DASH}</dd>
          <dt>${T("Persistance des pairs", "Peer persistence")}</dt><dd>${nodes ? (nodes.persisted ? T("fichier local", "local file") : T("mémoire seulement", "memory only")) : DASH}</dd>
        </dl>
        <p class="small muted" style="margin-top:12px">${T(
          "Le Portal ne génère pas de clés dans le navigateur. L'appairage se fait via l'API de la gateway, depuis l'appareil à ajouter : /api/v1/pair/request puis /api/v1/pair/accept. Chaque jeton est à usage unique et expire en 5 minutes.",
          "The Portal does not generate keys in the browser. Pairing uses the gateway API from the device being added: /api/v1/pair/request then /api/v1/pair/accept. Each token is single-use and expires in 5 minutes.",
        )}</p>
        <div class="form-actions"><a class="btn btn--sm" href="#/network">${T("Gérer les appareils", "Manage devices")}</a></div>
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Contribution et limites", "Contribution and limits")}</span><span class="section__hint">${settings ? esc(settings.source === "file" ? T("fichier", "file") : T("valeurs par défaut", "defaults")) : ""}</span></div>
      <div class="card">
        <form data-form="settings" novalidate>
          <div class="form-grid">
            <label class="field">
              <span class="field__label">${T("Palier d'usage", "Usage tier")}</span>
              <select class="select" name="tier" data-tier-select>${tierOptions(tier)}</select>
              <span class="field__hint">${T("Un palier fixe des plafonds ; « personnalisé » permet de les choisir.", "A tier sets caps; “custom” lets you choose them.")}</span>
            </label>
            <div class="field">
              <span class="field__label">${T("Configuration", "Configuration")}</span>
              <p class="field__hint mono" style="word-break:break-all">${esc(settings && settings.path ? settings.path : DASH)}</p>
            </div>
          </div>

          <div class="form-grid" style="margin-top:14px" data-custom-fields ${isCustom ? "" : "hidden"}>
            ${numberField("max_cpu_percent", T("CPU maximal", "Maximum CPU"), limits.max_cpu_percent ?? resources?.max_cpu_percent, T("en pourcentage de la machine", "percent of the machine"))}
            ${numberField("max_ram_percent", T("RAM maximale", "Maximum RAM"), limits.max_ram_percent ?? resources?.max_ram_percent, "")}
            ${numberField("max_bandwidth_percent", T("Bande passante maximale", "Maximum bandwidth"), limits.max_bandwidth_percent ?? resources?.max_bandwidth_percent, "")}
            ${numberField("max_gpu_percent", T("GPU maximal", "Maximum GPU"), limits.max_gpu_percent ?? resources?.max_gpu_percent, T("0 = aucun partage GPU", "0 = no GPU sharing"))}
          </div>

          <div class="alert alert--info" style="margin-top:14px">
            <div class="alert__body">
              <div class="alert__title">${T("Ce que ces limites sont", "What these limits are")}</div>
              <div class="alert__text">${T(
                "Des plafonds de partage consentis, pas des quotas imposés par le système. Le daemon indique « enforced = 0 » tant qu'aucune contrainte OS n'est posée.",
                "Consented sharing caps, not OS-enforced quotas. The daemon reports “enforced = 0” while no OS constraint is set.",
              )}${enforcedRam === 0 ? ` ${T("Mesuré maintenant : aucun quota OS.", "Measured now: no OS quota.")}` : ""}</div>
            </div>
          </div>

          <div class="form-actions">
            <button class="btn btn--primary" type="submit" data-save-settings>${T("Enregistrer les limites", "Save limits")}</button>
            <span class="small faint" data-settings-status role="status"></span>
          </div>
        </form>

        <div class="sep"></div>
        <div class="card__head"><span class="card__title">${T("Pause et reprise", "Pause and resume")}</span>${chip("unknown", T("non exposé ici", "not exposed here"))}</div>
        <p class="small muted">${T(
          "La pause bornée et la reprise existent en CLI. Leur état (pause.json) n'est pas exposé par la gateway : le Portal ne prétend donc pas l'afficher.",
          "Bounded pause and resume exist in the CLI. Their state (pause.json) is not exposed by the gateway, so the Portal does not pretend to show it.",
        )}</p>
        ${codeBlock(["polygone pause --duree 30m", "polygone reprendre"])}
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Confidentialité et données locales", "Privacy and local data")}</span></div>
      <div class="grid grid--2">
        <div class="card">
          <div class="card__head"><span class="card__title">${T("Ce que le Portal enregistre", "What the Portal stores")}</span></div>
          <ul class="list" style="border:0">
            <li class="list__item" style="background:transparent;padding:7px 0"><span class="list__main"><span class="list__title">${T("Favoris, thème, langue, intervalle", "Favorites, theme, language, interval")}</span><span class="list__meta">localStorage · jamais envoyé</span></span></li>
            <li class="list__item" style="background:transparent;padding:7px 0"><span class="list__main"><span class="list__title">${T("Aucune télémétrie, aucun compte", "No telemetry, no account")}</span><span class="list__meta">${T("aucune requête hors de cette origine", "no request outside this origin")}</span></span></li>
            <li class="list__item" style="background:transparent;padding:7px 0"><span class="list__main"><span class="list__title">${T("Aucun secret dans le navigateur", "No secret in the browser")}</span><span class="list__meta">${T("clés privées jamais servies par l'API", "private keys never served by the API")}</span></span></li>
          </ul>
          <div class="form-actions">
            <button class="btn btn--sm btn--danger" type="button" data-action="clear-local">${T("Effacer les préférences locales", "Clear local preferences")}</button>
          </div>
        </div>

        <div class="card">
          <div class="card__head"><span class="card__title">${T("Sauvegarde, mise à jour, désinstallation", "Backup, update, uninstall")}</span></div>
          <p class="small muted">${T("Ces commandes sont réelles. Lisez-les avant de les exécuter.", "These commands are real. Read them before running them.")}</p>
          <p class="small faint" style="margin-top:10px">${T("Sauvegarde de l'identité et des données", "Backup identity and data")}</p>
          ${codeBlock("cp -a ~/.polygone ~/.polygone.backup-$(date +%Y%m%d-%H%M%S)")}
          <p class="small faint" style="margin-top:10px">${T("Mise à jour par l'installateur", "Update with the installer")}</p>
          ${codeBlock("curl --proto '=https' --tlsv1.2 -fsSL https://raw.githubusercontent.com/lvs0/Polygone-Network/main/install.sh | bash")}
          <p class="small faint" style="margin-top:10px">${T("Désinstallation (énumère, puis confirme)", "Uninstall (lists, then confirms)")}</p>
          ${codeBlock(["polygone desinstaller", "polygone desinstaller --confirmer"])}
        </div>
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("À propos", "About")}</span></div>
      <div class="card">
        <dl class="kv">
          <dt>${T("Produit", "Product")}</dt><dd>Polygone Portal</dd>
          <dt>${T("Licence", "License")}</dt><dd>AGPL-3.0-or-later</dd>
          <dt>${T("Daemon", "Daemon")}</dt><dd>${esc(val(ctx, "daemon")?.daemon_version || DASH)}</dd>
          <dt>${T("Protocole", "Protocol")}</dt><dd>${esc(val(ctx, "daemon")?.protocol_version ?? DASH)}</dd>
          <dt>${T("Site public", "Public site")}</dt><dd><a href="./index.html">index.html</a></dd>
        </dl>
        <p class="small faint" style="margin-top:12px">${T(
          "Polygone ne vend aucune donnée, n'affiche aucune publicité et ne demande aucun compte. Aucun jeton POLY n'existe.",
          "Polygone sells no data, shows no advertising, and requires no account. No POLY token exists.",
        )}</p>
      </div>
    </div>`;

  return page(ctx, {
    title: T("Paramètres", "Settings"),
    lead: T("Identité, réseau, contribution, confidentialité et préférences locales.", "Identity, network, contribution, privacy, and local preferences."),
    body,
  });
}

/* ── Réseau ────────────────────────────────────────────────────── */

export function renderNetwork(ctx) {
  const status = val(ctx, "status");
  const nodes = val(ctx, "nodes");
  const list = nodes && Array.isArray(nodes.nodes) ? nodes.nodes : [];
  const rows = list
    .map((node) => {
      const active = node.active === true;
      return `<tr>
        <td>
          <div class="list__title">${esc(node.device_name || T("appareil sans nom", "unnamed device"))}</div>
          <div class="list__meta mono" title="${esc(node.node_id || "")}">${esc(fingerprint(node.node_id, 12, 6))}</div>
        </td>
        <td>${active ? chip("ok", T("actif", "active")) : chip("unknown", T("inactif", "inactive"))}</td>
        <td>${esc(node.last_seen ? ago(node.last_seen) : DASH)}</td>
        <td>${node.latency_ms == null ? `<span class="faint">${T("non mesurée", "unmeasured")}</span>` : `${node.latency_ms} ms`}</td>
        <td>${Array.isArray(node.services) && node.services.length ? esc(node.services.join(", ")) : `<span class="faint">${T("aucun", "none")}</span>`}</td>
        <td class="tar"><button class="btn btn--sm btn--danger" type="button" data-action="revoke" data-id="${esc(node.node_id)}" data-name="${esc(node.device_name || fingerprint(node.node_id, 10, 4))}">${T("Révoquer", "Revoke")}</button></td>
      </tr>`;
    })
    .join("");

  const body = `${errorNote(ctx, "nodes", T("Liste des pairs", "Peer list"))}
    <div class="grid grid--4">
      ${stat(T("Pairs connus", "Known peers"), nodes && finite(nodes.count) ? nodes.count : DASH, "", nodes && nodes.persisted ? T("persistés", "persisted") : T("mémoire seulement", "memory only"))}
      ${stat(T("Actifs (5 min)", "Active (5 min)"), nodes && finite(nodes.active) ? nodes.active : DASH, "", T("vus récemment", "seen recently"))}
      ${stat(T("Latence médiane", "Median latency"), status && status.latency_ms_median != null ? status.latency_ms_median : DASH, status && status.latency_ms_median != null ? "ms" : "", status && status.latency_ms_median != null ? T("mesures ping/pong", "ping/pong measurements") : T("aucune mesure", "no measurement"))}
      ${stat(T("Uptime gateway", "Gateway uptime"), status ? uptime(status.uptime_seconds) : DASH, "", T("depuis le démarrage", "since start"))}
    </div>

    <div class="card card--flush" style="margin-top:14px">
      <div class="card__head" style="padding:16px 16px 0;margin-bottom:8px">
        <span class="card__title">${T("Appareils appairés", "Paired devices")}</span>
        <span class="card__actions small faint">${T("révocation locale", "local revocation")}</span>
      </div>
      ${
        list.length
          ? `<div class="table-wrap" style="border:0;border-top:1px solid var(--border);border-radius:0">
              <table class="table">
                <thead><tr><th>${T("Appareil", "Device")}</th><th>${T("État", "State")}</th><th>${T("Vu", "Seen")}</th><th>${T("Latence", "Latency")}</th><th>${T("Services", "Services")}</th><th></th></tr></thead>
                <tbody>${rows}</tbody>
              </table>
            </div>`
          : empty(
              T("Aucun appareil appairé", "No paired device"),
              T(
                "La table est joignable et vide. L'appairage se fait depuis l'appareil à ajouter, via /api/v1/pair/request puis /api/v1/pair/accept.",
                "The table is reachable and empty. Pairing is initiated by the device being added, via /api/v1/pair/request then /api/v1/pair/accept.",
              ),
            )
      }
    </div>

    <div class="grid grid--2" style="margin-top:14px">
      <div class="card">
        <div class="card__head"><span class="card__title">${T("Découverte LAN", "LAN discovery")}</span>${chip("warn", T("CLI seulement", "CLI only"))}</div>
        <p class="small muted">${T(
          "La découverte mesh n'est pas exposée par la gateway. Le Portal montre uniquement les pairs appairés ci-dessus.",
          "Mesh discovery is not exposed by the gateway. The Portal only shows paired peers above.",
        )}</p>
        ${codeBlock(["polygone voisins --duree 5", "polygone annoncer --relay 127.0.0.1:7000"])}
      </div>
      ${renderEvents(ctx, {
        limit: 8,
        kinds: ["pair_request", "pair_accepted", "node_revoked", "node_seen", "ping_issued", "rtt_measured"],
        title: T("Événements réseau", "Network events"),
      })}
    </div>`;

  return page(ctx, {
    title: T("Réseau", "Network"),
    lead: T("Pairs appairés, confiance locale et mesures réellement observées.", "Paired peers, local trust, and actually observed measurements."),
    actions: `<button class="btn btn--sm" type="button" data-action="refresh">${T("Actualiser", "Refresh")}</button>`,
    body,
  });
}

/* ── Activité ──────────────────────────────────────────────────── */

const ACTIVITY_FILTERS = [
  { id: "all", label: { fr: "Tout", en: "All" }, kinds: null },
  { id: "tasks", label: { fr: "Tâches", en: "Tasks" }, kinds: ["task_created", "task_cancelled", "task_resumed", "task_expired"] },
  { id: "network", label: { fr: "Réseau", en: "Network" }, kinds: ["pair_request", "pair_accepted", "node_seen", "node_revoked", "ping_issued", "rtt_measured"] },
  { id: "resources", label: { fr: "Ressources", en: "Resources" }, kinds: ["resources"] },
  { id: "daemon", label: { fr: "Daemon", en: "Daemon" }, kinds: ["daemon_up", "daemon_absent"] },
  { id: "settings", label: { fr: "Réglages", en: "Settings" }, kinds: ["settings_updated"] },
];

function taskStateLabel(state) {
  return {
    created: T("créée", "created"),
    validated: T("validée", "validated"),
    published: T("publiée", "published"),
    assigned: T("assignée", "assigned"),
    accepted: T("acceptée", "accepted"),
    running: T("en cours", "running"),
    succeeded: T("réussie", "succeeded"),
    failed: T("échouée", "failed"),
    cancelled: T("annulée", "cancelled"),
    expired: T("expirée", "expired"),
  }[state] || String(state || DASH);
}

function taskTone(state) {
  if (state === "succeeded") return "ok";
  if (state === "failed" || state === "expired") return "bad";
  if (state === "cancelled") return "warn";
  if (state === "running" || state === "accepted" || state === "assigned") return "info";
  return "unknown";
}

function isTerminal(state) {
  return ["succeeded", "failed", "cancelled", "expired"].includes(state);
}

export function renderTasksTable(ctx, { limit = 20 } = {}) {
  const pageData = val(ctx, "tasks");
  if (!pageData) {
    return `<div class="card">
      <div class="card__head"><span class="card__title">${T("Tâches", "Tasks")}</span>${chip("unknown", T("Non mesuré", "Unmeasured"))}</div>
      <p class="small muted">${T("Le magasin de tâches n'est pas lisible.", "The task store cannot be read.")}</p>
    </div>`;
  }
  const tasks = (Array.isArray(pageData.tasks) ? pageData.tasks : []).slice(0, limit);
  const rows = tasks
    .map((task) => {
      const spec = task.spec || {};
      const result = task.result || null;
      return `<tr>
        <td class="mono" title="${esc(spec.id || "")}">${esc(fingerprint(spec.id, 10, 5))}</td>
        <td>${esc(spec.kind || DASH)}</td>
        <td>${esc(spec.owner || DASH)}</td>
        <td>${chip(taskTone(task.state), taskStateLabel(task.state))}</td>
        <td>${esc(task.created_at ? ago(task.created_at) : DASH)}</td>
        <td class="mono">${esc(result && result.output_hash ? fingerprint(result.output_hash, 10, 6) : DASH)}</td>
        <td class="tar">${
          isTerminal(task.state)
            ? `<span class="faint small">${esc(task.last_error || DASH)}</span>`
            : `<button class="btn btn--sm" type="button" data-action="cancel-task" data-id="${esc(spec.id)}">${T("Annuler", "Cancel")}</button>`
        }</td>
      </tr>`;
    })
    .join("");

  return `<div class="card card--flush">
    <div class="card__head" style="padding:16px 16px 0;margin-bottom:8px">
      <span class="card__title">${T("Tâches", "Tasks")}</span>
      <span class="card__actions small faint">${pageData.executor_attached === true ? T("exécuteur local attaché", "local executor attached") : T("exécuteur local absent", "no local executor")}</span>
    </div>
    ${
      tasks.length
        ? `<div class="table-wrap" style="border:0;border-top:1px solid var(--border);border-radius:0">
            <table class="table">
              <thead><tr><th>ID</th><th>${T("Type", "Kind")}</th><th>${T("Propriétaire", "Owner")}</th><th>${T("État", "State")}</th><th>${T("Créée", "Created")}</th><th>${T("Hash de sortie", "Output hash")}</th><th></th></tr></thead>
              <tbody>${rows}</tbody>
            </table>
          </div>`
        : empty(
            T("Aucune tâche", "No task"),
            T("Le magasin est joignable et vide. Créez une tâche echo ou blake3 dans Compute.", "The store is reachable and empty. Create an echo or blake3 task in Compute."),
            `<a class="btn btn--sm" href="#/compute">${T("Ouvrir Compute", "Open Compute")}</a>`,
          )
    }
    <p class="small faint" style="padding:12px 16px">${T(
      "L'historique de consommation n'existe pas : les tâches terminées restent, mais aucun graphique de ressources n'est prétendu.",
      "No consumption history exists: finished tasks remain, but no resource graph is claimed.",
    )}</p>
  </div>`;
}

export function renderActivity(ctx) {
  const filterId = ctx.eventFilter || "all";
  const filter = ACTIVITY_FILTERS.find((entry) => entry.id === filterId) || ACTIVITY_FILTERS[0];
  const tabs = ACTIVITY_FILTERS.map(
    (entry) => `<button class="tab" type="button" role="tab" aria-selected="${entry.id === filterId}" data-action="event-filter" data-filter="${entry.id}">${text(entry.label)}</button>`,
  ).join("");

  const pageData = val(ctx, "events");
  const body = `${staleBanner(ctx)}
    <div class="card">
      <div class="card__head">
        <span class="card__title">${T("Flux d'événements", "Event stream")}</span>
        <span class="card__actions small faint">${pageData ? `${pageData.events.length} / ${finite(pageData.capacity) ? pageData.capacity : DASH} · ${T("perte", "dropped")} ${finite(pageData.dropped_total) ? pageData.dropped_total : DASH}` : DASH}</span>
      </div>
      <div class="tabs" role="tablist" aria-label="${T("Filtrer les événements", "Filter events")}">${tabs}</div>
      <p class="small faint">${T("Le flux est borné ; une perte est signalée, jamais masquée.", "The stream is bounded; loss is reported, never hidden.")}</p>
    </div>
    <div style="margin-top:14px">
      ${renderEvents(ctx, { limit: 100, kinds: filter.kinds, title: T("Événements", "Events") })}
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Tâches", "Tasks")}</span><span class="section__hint">${T("créées, en cours, terminées", "created, running, finished")}</span></div>
      ${renderTasksTable(ctx, { limit: 30 })}
    </div>`;

  return page(ctx, {
    title: T("Activité", "Activity"),
    lead: T("Événements et tâches réellement observés depuis le démarrage de la gateway. Rien n'est reconstitué.", "Events and tasks actually observed since the gateway started. Nothing is reconstructed."),
    actions: `<button class="btn btn--sm" type="button" data-action="refresh">${T("Actualiser", "Refresh")}</button>`,
    body,
  });
}

/* ── Compute : pools et jobs du plan de contrôle ────────────────── */

function jobStateChip(state) {
  const map = {
    created: ["unknown", T("Créé", "Created")],
    validating: ["unknown", T("Validation", "Validating")],
    queued: ["warn", T("En file", "Queued")],
    leased: ["warn", T("Loué", "Leased")],
    accepted: ["warn", T("Accepté", "Accepted")],
    running: ["warn", T("En cours", "Running")],
    retry_wait: ["warn", T("Nouvelle tentative", "Retry wait")],
    succeeded: ["ok", T("Réussi", "Succeeded")],
    failed: ["bad", T("Échoué", "Failed")],
    cancelled: ["bad", T("Annulé", "Cancelled")],
    expired: ["bad", T("Expiré", "Expired")],
  };
  const [tone, label] = map[state] || ["unknown", String(state || DASH)];
  return chip(tone, label);
}

function renderPools(ctx) {
  const data = val(ctx, "pools");
  const pools = data && Array.isArray(data.pools) ? data.pools : [];
  const items = pools
    .map((pool) => {
      const members = Array.isArray(pool.members) ? pool.members : [];
      return `<li class="list__item">
        <span class="list__main">
          <span class="list__title">${esc(pool.name || DASH)} <span class="mono small faint">${esc(pool.id || "")}</span></span>
          <span class="list__meta">${T("propriétaire", "owner")} ${esc(pool.owner || DASH)} · ${members.length} ${T("membre(s)", "member(s)")}${members.length ? ` — ${esc(members.join(", "))}` : ""}</span>
        </span>
      </li>`;
    })
    .join("");

  return `<div class="section">
    <div class="section__head"><span class="section__title">${T("Pools privés", "Private pools")}</span><span class="section__hint">${T("appartenance explicite, pas de découverte publique", "explicit membership, no public discovery")}</span></div>
    ${errorNote(ctx, "pools", T("Pools", "Pools"))}
    <div class="grid grid--2">
      <div class="card">
        <div class="card__head"><span class="card__title">${T("Créer un pool", "Create a pool")}</span>${chip("warn", T("confiance explicite", "explicit trust"))}</div>
        <form data-form="pool">
          <div class="form-grid">
            <label class="field"><span class="field__label">${T("Nom", "Name")}</span><input class="input" name="name" maxlength="64" required placeholder="lab"></label>
            <label class="field"><span class="field__label">${T("Propriétaire", "Owner")}</span><input class="input" name="owner" maxlength="64" required value="portal"></label>
          </div>
          <div class="form-actions">
            <button class="btn btn--primary" type="submit">${T("Créer le pool", "Create pool")}</button>
            <span class="small faint" data-form-status role="status"></span>
          </div>
        </form>
        <p class="small faint" style="margin-top:10px">${T("Un membre de pool est un pair de confiance : il peut recevoir les entrées des tâches qu'il exécute.", "A pool member is a trusted peer: it can receive the inputs of the tasks it runs.")}</p>
      </div>
      <div class="card">
        <div class="card__head"><span class="card__title">${T("Pools enregistrés", "Registered pools")}</span><span class="card__actions small faint">${data ? `${pools.length}` : DASH}</span></div>
        ${pools.length ? `<ul class="list">${items}</ul>` : empty(T("Aucun pool", "No pool"), T("Le magasin est joignable et vide. Créez un pool pour soumettre un job.", "The store is reachable and empty. Create a pool to submit a job."))}
        ${pools.length ? `<form data-form="pool-member" style="margin-top:12px">
          <div class="form-grid">
            <label class="field"><span class="field__label">${T("Pool", "Pool")}</span><select class="select" name="pool_id">${pools.map((pool) => `<option value="${esc(pool.id)}">${esc(pool.name || pool.id)}</option>`).join("")}</select></label>
            <label class="field"><span class="field__label">${T("Identifiant du nœud", "Node identifier")}</span><input class="input" name="node_id" maxlength="64" required placeholder="node-a"></label>
          </div>
          <div class="form-actions">
            <button class="btn btn--sm" type="submit">${T("Ajouter le membre", "Add member")}</button>
            <span class="small faint" data-form-status role="status"></span>
          </div>
        </form>` : ""}
      </div>
    </div>
  </div>`;
}

function renderJobs(ctx) {
  const poolData = val(ctx, "pools");
  const pools = poolData && Array.isArray(poolData.pools) ? poolData.pools : [];
  const data = val(ctx, "jobs");
  const jobs = data && Array.isArray(data.jobs) ? data.jobs : [];
  const terminalStates = ["succeeded", "failed", "cancelled", "expired"];

  const rows = jobs
    .map((job) => {
      const spec = job.spec || {};
      const states =
        job.task_states && typeof job.task_states === "object" ? Object.values(job.task_states) : [];
      const succeeded = states.filter((state) => state === "succeeded").length;
      const firstTask = Array.isArray(spec.tasks) && spec.tasks.length ? spec.tasks[0] : null;
      const id = spec.id || "";
      const terminal = terminalStates.includes(job.state);
      return `<tr>
        <td class="mono" title="${esc(id)}">${esc(fingerprint(id, 10, 5))}</td>
        <td>${esc(spec.name || DASH)}</td>
        <td>${esc(firstTask && firstTask.kind ? firstTask.kind : DASH)}</td>
        <td>${jobStateChip(job.state)}</td>
        <td class="mono">${succeeded}/${states.length || DASH}</td>
        <td>${esc(job.created_at ? ago(job.created_at) : DASH)}</td>
        <td class="tar">
          <button class="btn btn--sm" type="button" data-action="job-results" data-id="${esc(id)}" aria-expanded="false">${T("Résultats", "Results")}</button>
          ${
            terminal
              ? `<span class="faint small">${esc(job.last_error || "")}</span>`
              : `<button class="btn btn--sm" type="button" data-action="cancel-job" data-id="${esc(id)}">${T("Annuler", "Cancel")}</button>`
          }
        </td>
      </tr>
      <tr hidden data-results-row="${esc(id)}"><td colspan="7"><div class="code-block" data-results-for="${esc(id)}">${T("Lecture…", "Reading…")}</div></td></tr>`;
    })
    .join("");

  const poolOptions = pools
    .map((pool) => `<option value="${esc(pool.id)}">${esc(pool.name || pool.id)}</option>`)
    .join("");

  return `<div class="section">
    <div class="section__head"><span class="section__title">${T("Jobs batch", "Batch jobs")}</span><span class="section__hint">${T("bail, retry borné, résultat recalculé", "lease, bounded retry, recomputed result")}</span></div>
    ${errorNote(ctx, "jobs", T("Jobs", "Jobs"))}
    <div class="card">
      <div class="card__head"><span class="card__title">${T("Soumettre un job", "Submit a job")}</span>${pools.length ? chip("ok", T("pool disponible", "pool available")) : chip("warn", T("créez un pool d'abord", "create a pool first"))}</div>
      ${
        pools.length
          ? `<form data-form="job">
        <div class="form-grid">
          <label class="field"><span class="field__label">${T("Pool", "Pool")}</span><select class="select" name="pool_id" required>${poolOptions}</select></label>
          <label class="field"><span class="field__label">${T("Propriétaire", "Owner")}</span><input class="input" name="owner" maxlength="64" required value="portal"></label>
          <label class="field"><span class="field__label">${T("Nom", "Name")}</span><input class="input" name="name" maxlength="64" required placeholder="sample batch"></label>
          <label class="field"><span class="field__label">${T("Type", "Kind")}</span><select class="select" name="kind"><option value="blake3">blake3</option><option value="echo">echo</option></select></label>
          <label class="field"><span class="field__label">${T("Tâches", "Tasks")}</span><input class="input" type="number" name="task_count" min="1" max="64" value="2"></label>
          <label class="field"><span class="field__label">${T("Sortie max (octets)", "Max output (bytes)")}</span><input class="input" type="number" name="max_output_bytes" min="1" value="65536"></label>
        </div>
        <label class="field" style="margin-top:12px">
          <span class="field__label">${T("Entrée (texte)", "Input (text)")}</span>
          <input class="input" name="input" placeholder="polygone" maxlength="2000">
          <span class="field__hint">${T("Encodée en hexadécimal avant envoi. L'empreinte BLAKE3 de la charge est dérivée par la gateway.", "Hex-encoded before sending. The gateway derives the workload BLAKE3 digest.")}</span>
        </label>
        <div class="form-actions">
          <button class="btn btn--primary" type="submit">${T("Soumettre le job", "Submit job")}</button>
          <span class="small faint" data-form-status role="status"></span>
        </div>
      </form>`
          : `<p class="small muted">${T("Un job appartient à un pool : créez d'abord un pool ci-dessus. Le worker local de la gateway prend le bail ; un worker distant peut le prendre depuis un autre hôte.", "A job belongs to a pool: create one above first. The gateway's local worker takes the lease; a remote worker can take it from another host.")}</p>`
      }
    </div>
    <div class="card card--flush" style="margin-top:14px">
      <div class="card__head" style="padding:16px 16px 0;margin-bottom:8px">
        <span class="card__title">${T("Jobs du pool", "Pool jobs")}</span>
        <span class="card__actions small faint">${data ? `${jobs.length}` : DASH}</span>
      </div>
      ${
        jobs.length
          ? `<div class="table-wrap" style="border:0;border-top:1px solid var(--border);border-radius:0">
            <table class="table">
              <thead><tr><th>ID</th><th>${T("Nom", "Name")}</th><th>${T("Type", "Kind")}</th><th>${T("État", "State")}</th><th>${T("Réussies", "Succeeded")}</th><th>${T("Créé", "Created")}</th><th></th></tr></thead>
              <tbody>${rows}</tbody>
            </table>
          </div>`
          : empty(T("Aucun job", "No job"), T("Le magasin est joignable et vide. Soumettez un job batch ci-dessus.", "The store is reachable and empty. Submit a batch job above."))
      }
      <p class="small faint" style="padding:12px 16px">${T("Un checksum prouve que l'artefact reçu correspond à son empreinte, pas la correction du calcul. La vérification L1 reste une comparaison locale explicite.", "A checksum proves the received artifact matches its hash, not that the computation is correct. L1 verification remains an explicit local comparison.")}</p>
    </div>
  </div>`;
}

/* ── Compute ───────────────────────────────────────────────────── */

export function renderCompute(ctx) {
  const resources = val(ctx, "resources");
  const usage = val(ctx, "usage");
  const tasks = val(ctx, "tasks");
  const nodes = val(ctx, "nodes");
  const ram = resources && resources.ram_capacity ? resources.ram_capacity : {};
  const storage = resources && resources.storage_capacity ? resources.storage_capacity : {};
  const nodeList = nodes && Array.isArray(nodes.nodes) ? nodes.nodes : [];

  const body = `${errorNote(ctx, "resources", T("Ressources", "Resources"))}
    <div class="grid grid--4">
      ${stat(T("CPU mesuré", "Measured CPU"), resources && finite(resources.cpu_cores) ? resources.cpu_cores : DASH, resources && finite(resources.cpu_cores) ? T("cœurs", "cores") : "", resources && finite(resources.max_cpu_percent) ? `${T("pool", "pool")} ${percent(resources.max_cpu_percent)}` : "")}
      ${stat(T("RAM mesurée", "Measured RAM"), ram.measured != null ? esc(bytes(ram.measured)) : DASH, "", ram.reservable != null ? `${bytes(ram.reservable)} ${T("réservables", "reservable")}` : "")}
      ${stat(T("RAM réservée", "Reserved RAM"), usage ? esc(bytes(usage.reserved_ram_bytes)) : DASH, "", usage ? `${finite(usage.reserved_cpu_cores) ? usage.reserved_cpu_cores : DASH} ${T("cœurs", "cores")}` : "")}
      ${stat(T("Contrainte OS", "OS constraint"), ram.enforced != null ? esc(bytes(ram.enforced)) : DASH, "", ram.enforced === 0 ? T("aucun quota posé", "no quota set") : "")}
    </div>

    ${renderPools(ctx)}
    ${renderJobs(ctx)}

    <div class="grid grid--2" style="margin-top:14px">
      <div class="card">
        <div class="card__head"><span class="card__title">${T("Créer une tâche", "Create a task")}</span>${tasks ? chip(tasks.executor_attached ? "ok" : "warn", tasks.executor_attached ? T("exécuteur attaché", "executor attached") : T("exécution locale absente", "no local execution")) : chip("unknown", T("non mesuré", "unmeasured"))}</div>
        <form data-form="task">
          <div class="form-grid">
            <label class="field">
              <span class="field__label">${T("Type", "Kind")}</span>
              <select class="select" name="kind">
                <option value="echo">echo</option>
                <option value="blake3">blake3</option>
              </select>
            </label>
            <label class="field">
              <span class="field__label">${T("Propriétaire", "Owner")}</span>
              <input class="input" name="owner" value="portal" maxlength="64" required>
            </label>
          </div>
          <label class="field" style="margin-top:12px">
            <span class="field__label">${T("Entrée (texte)", "Input (text)")}</span>
            <input class="input" name="input" placeholder="${T("bonjour", "hello")}" maxlength="2000">
            <span class="field__hint">${T("Encodée en hexadécimal avant envoi. Maximum 64 Kio côté API.", "Hex-encoded before sending. API limit is 64 KiB.")}</span>
          </label>

          <details style="margin-top:12px">
            <summary class="small muted" style="cursor:pointer">${T("Emprunt pair-à-pair (avancé, non prouvé sur deux hôtes)", "Peer borrowing (advanced, unproven on two hosts)")}</summary>
            <div class="form-grid" style="margin-top:10px">
              <label class="field">
                <span class="field__label">${T("Nœud cible (pair appairé)", "Target node (paired peer)")}</span>
                <select class="select" name="target_node">
                  <option value="">${T("exécution locale", "local execution")}</option>
                  ${nodeList.map((node) => `<option value="${esc(node.node_id)}">${esc(node.device_name || fingerprint(node.node_id, 10, 4))}</option>`).join("")}
                </select>
              </label>
              <label class="field">
                <span class="field__label">${T("Relais", "Relay")}</span>
                <input class="input" name="relay" placeholder="127.0.0.1:7000">
              </label>
            </div>
            <label class="form-row small" style="margin-top:10px">
              <input type="checkbox" name="verify_local">
              <span>${T("Recalculer localement et comparer (vérification L1)", "Recompute locally and compare (L1 verification)")}</span>
            </label>
            <p class="small faint" style="margin-top:8px">${T("Le parcours principal est le pool/job exécuté par polygone-node worker ; cet emprunt est un chemin avancé distinct.", "The main path is the pool/job run by polygone-node worker; this borrow path is a separate advanced flow.")}</p>
          </details>

          <div class="form-actions">
            <button class="btn btn--primary" type="submit">${T("Créer la tâche", "Create task")}</button>
            <span class="small faint" data-task-status role="status"></span>
          </div>
        </form>
      </div>

      <div class="card">
        <div class="card__head"><span class="card__title">${T("Ce que Compute garantit", "What Compute guarantees")}</span></div>
        <ul class="list" style="border:0">
          <li class="list__item" style="background:transparent;padding:7px 0"><span class="list__main"><span class="list__title">${T("Sortie vérifiée", "Verified output")}</span><span class="list__meta">${T("hash BLAKE3 recalculé par la gateway ; signature ML-DSA-65 seulement si exécuteur local attaché", "BLAKE3 hash recomputed by the gateway; ML-DSA-65 signature only with a local executor attached")}</span></span></li>
          <li class="list__item" style="background:transparent;padding:7px 0"><span class="list__main"><span class="list__title">${T("Permissions refusées", "Denied permissions")}</span><span class="list__meta">${T("echo/blake3 : réseau et écriture disque refusés, pas un sandbox OS", "echo/blake3: network and disk writes denied, not an OS sandbox")}</span></span></li>
          <li class="list__item" style="background:transparent;padding:7px 0"><span class="list__main"><span class="list__title">${T("Limites du palier", "Tier limits")}</span><span class="list__meta">${T("plafonds de partage, pas une garantie OS", "sharing caps, not an OS guarantee")}</span></span></li>
        </ul>
        <p class="small faint" style="margin-top:10px">${T(
          "Un test local ne prouve pas une exécution distribuée. Le quorum multi-producteur reste différé.",
          "A local test does not prove distributed execution. Multi-producer quorum remains deferred.",
        )}</p>
        <div class="form-actions"><a class="btn btn--sm" href="#/settings">${T("Régler les limites", "Set limits")}</a></div>
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Ressources du daemon", "Daemon resources")}</span><span class="section__hint">${T("mesuré, réservé, contraint", "measured, reserved, enforced")}</span></div>
      <div class="card">
        <div class="grid grid--2">
          ${meter({ label: T("RAM", "RAM"), value: ram.reservable ?? null, max: ram.measured ?? null, textValue: ram.reservable != null && ram.measured != null ? `${bytes(ram.reservable)} / ${bytes(ram.measured)}` : DASH, hint: T("réservable sur mesuré", "reservable over measured") })}
          ${meter({ label: T("Stockage", "Storage"), value: storage.reservable ?? null, max: storage.measured ?? null, textValue: storage.reservable != null && storage.measured != null ? `${bytes(storage.reservable)} / ${bytes(storage.measured)}` : DASH, hint: T("réservable sur mesuré", "reservable over measured") })}
        </div>
        <div class="meter__legend" style="margin-top:12px">
          <span>${T("Refus par motif", "Refusals by reason")} : ${usage && usage.refusals && Object.keys(usage.refusals).length ? esc(Object.entries(usage.refusals).map(([key, value]) => `${key} ${value}`).join(" · ")) : DASH}</span>
        </div>
      </div>
    </div>

    <div class="section">
      <div class="section__head"><span class="section__title">${T("Tâches récentes", "Recent tasks")}</span></div>
      ${renderTasksTable(ctx, { limit: 20 })}
    </div>`;

  return page(ctx, {
    title: T("Compute", "Compute"),
    lead: T("Ressources réellement mesurées, tâches bornées et résultats vérifiés.", "Actually measured resources, bounded tasks, and verified results."),
    actions: `<button class="btn btn--sm" type="button" data-action="refresh">${T("Actualiser", "Refresh")}</button>`,
    body,
  });
}

export function renderNotFound(ctx) {
  return page(ctx, {
    title: T("Page introuvable", "Page not found"),
    body: empty(T("Cette adresse n'existe pas", "This address does not exist"), "", `<a class="btn" href="#/home">${T("Retour à l'accueil", "Back home")}</a>`),
  });
}

export function render(ctx) {
  const route = ctx.route || { name: "home" };
  switch (route.name) {
    case "home":
      return renderHome(ctx);
    case "favorites":
      return renderFavorites(ctx);
    case "services":
      return renderServices(ctx);
    case "service":
      return renderService(ctx, route.param);
    case "settings":
      return renderSettings(ctx);
    case "network":
      return renderNetwork(ctx);
    case "activity":
      return renderActivity(ctx);
    case "compute":
      return renderCompute(ctx);
    default:
      return renderNotFound(ctx);
  }
}

export { SERVICES, serviceMeta };
