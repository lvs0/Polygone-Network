/* ────────────────────────────────────────────────────────────────
   Polygone Portal — accès aux données réelles
   Toutes les lectures passent par la gateway locale. Une valeur
   absente reste absente : `null` n'est jamais remplacé par zéro.
   ──────────────────────────────────────────────────────────────── */

export class ApiError extends Error {
  constructor(status, code, detail, hint) {
    super(detail || code || `HTTP ${status}`);
    this.name = "ApiError";
    this.status = status;
    this.code = code || `http_${status}`;
    this.detail = detail || "";
    this.hint = hint || "";
  }
}

const DEFAULT_TIMEOUT_MS = 8000;

async function request(path, options = {}) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), options.timeoutMs || DEFAULT_TIMEOUT_MS);
  try {
    const response = await fetch(path, {
      cache: "no-store",
      credentials: "same-origin",
      signal: controller.signal,
      ...options,
      headers: {
        Accept: "application/json",
        ...(options.body ? { "Content-Type": "application/json" } : {}),
        ...(options.headers || {}),
      },
    });
    const text = await response.text();
    let body = null;
    if (text) {
      try {
        body = JSON.parse(text);
      } catch {
        body = null;
      }
    }
    if (!response.ok) {
      throw new ApiError(
        response.status,
        body && body.error,
        body && (body.detail || body.hint || body.error),
        body && body.hint,
      );
    }
    return body;
  } catch (error) {
    if (error instanceof ApiError) throw error;
    if (error && error.name === "AbortError") {
      throw new ApiError(0, "timeout", "délai dépassé");
    }
    throw new ApiError(0, "unreachable", error && error.message ? error.message : "gateway injoignable");
  } finally {
    clearTimeout(timer);
  }
}

export const api = {
  get: (path, options) => request(path, { method: "GET", ...options }),
  post: (path, body, options) =>
    request(path, {
      method: "POST",
      body: body === undefined ? undefined : JSON.stringify(body),
      ...options,
    }),
};

/* Les routes lues par le Portal. Chaque domaine est indépendant : une
   gateway antérieure qui ne sert pas une route laisse ce domaine en
   erreur nommée, sans empêcher les autres de s'afficher. */
export const ROUTES = {
  status: "/api/v1/network/status",
  diagnostics: "/api/v1/diagnostics",
  services: "/api/v1/services",
  identity: "/api/v1/identity",
  daemon: "/api/v1/daemon",
  resources: "/api/v1/resources",
  settings: "/api/v1/settings",
  usage: "/api/v1/usage",
  nodes: "/api/v1/nodes",
  events: "/api/v1/events?limit=100",
  tasks: "/api/v1/tasks?limit=50",
  pools: "/api/v1/pools",
  jobs: "/api/v1/jobs?limit=50",
};

const DOMAINS = Object.keys(ROUTES);

/** Photographie complète : chaque domaine réussit ou échoue seul. */
export async function snapshot() {
  const results = await Promise.allSettled(
    DOMAINS.map((domain) => api.get(ROUTES[domain])),
  );
  const data = {};
  const errors = {};
  results.forEach((result, index) => {
    const domain = DOMAINS[index];
    if (result.status === "fulfilled") {
      data[domain] = result.value;
    } else {
      errors[domain] = result.reason;
    }
  });
  return { data, errors, at: Date.now() };
}

/* ── Formatage honnête ─────────────────────────────────────────── */

export const DASH = "—";

export function finite(value) {
  return typeof value === "number" && Number.isFinite(value);
}

export function number(value, options = {}) {
  if (!finite(value)) return DASH;
  return new Intl.NumberFormat(undefined, options).format(value);
}

export function bytes(value) {
  if (!finite(value)) return DASH;
  if (value === 0) return "0 B";
  const units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
  let index = 0;
  let current = value;
  while (current >= 1024 && index < units.length - 1) {
    current /= 1024;
    index += 1;
  }
  const digits = current >= 100 || index === 0 ? 0 : current >= 10 ? 1 : 2;
  return `${current.toFixed(digits)} ${units[index]}`;
}

export function gb(value) {
  if (!finite(value)) return DASH;
  return `${value.toFixed(value >= 10 ? 0 : 1)} Gio`;
}

export function mbps(value) {
  if (!finite(value)) return DASH;
  return `${value.toFixed(value >= 10 ? 0 : 1)} Mbit/s`;
}

export function percent(value) {
  if (!finite(value)) return DASH;
  return `${Math.round(value)} %`;
}

function locale() {
  return document.documentElement.lang || "fr";
}

export function clock(unixSeconds) {
  if (!finite(unixSeconds) || unixSeconds <= 0) return DASH;
  return new Date(unixSeconds * 1000).toLocaleTimeString(locale(), {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export function dateTime(unixSeconds) {
  if (!finite(unixSeconds) || unixSeconds <= 0) return DASH;
  return new Date(unixSeconds * 1000).toLocaleString(locale(), {
    dateStyle: "medium",
    timeStyle: "short",
  });
}

export function ago(unixSeconds) {
  if (!finite(unixSeconds) || unixSeconds <= 0) return DASH;
  const seconds = Math.max(0, Math.floor(Date.now() / 1000) - unixSeconds);
  try {
    const format = new Intl.RelativeTimeFormat(locale(), { numeric: "auto" });
    if (seconds < 60) return format.format(-seconds, "second");
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return format.format(-minutes, "minute");
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return format.format(-hours, "hour");
    return format.format(-Math.floor(hours / 24), "day");
  } catch {
    return `${seconds} s`;
  }
}

export function uptime(seconds) {
  if (!finite(seconds)) return DASH;
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (days > 0) return `${days} j ${hours} h`;
  if (hours > 0) return `${hours} h ${minutes} min`;
  return `${minutes} min`;
}

export function fingerprint(hex, head = 12, tail = 6) {
  if (typeof hex !== "string" || hex.length === 0) return DASH;
  if (hex.length <= head + tail + 1) return hex;
  return `${hex.slice(0, head)}…${hex.slice(-tail)}`;
}

/** Libellé d'un état de tâche, sans embellissement. */
export function taskState(state) {
  return {
    created: "créée",
    validated: "validée",
    published: "publiée",
    assigned: "assignée",
    accepted: "acceptée",
    running: "en cours",
    succeeded: "réussie",
    failed: "échouée",
    cancelled: "annulée",
    expired: "expirée",
  }[state] || String(state || DASH);
}

/** Niveau d'un état de service : `live`, `partial`, `absent`. */
export function serviceTone(state) {
  if (state === "live") return "ok";
  if (state === "partial") return "warn";
  return "unknown";
}

/* ── Stockage local (préférences uniquement, jamais de secret) ─── */

const PREFIX = "polygone.portal.";

export const store = {
  get(key, fallback = null) {
    try {
      const raw = localStorage.getItem(PREFIX + key);
      return raw === null ? fallback : JSON.parse(raw);
    } catch {
      return fallback;
    }
  },
  set(key, value) {
    try {
      localStorage.setItem(PREFIX + key, JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  },
  remove(key) {
    try {
      localStorage.removeItem(PREFIX + key);
    } catch {
      /* stockage indisponible : la session reste utilisable */
    }
  },
};

/** Copie sans jamais lever : le bouton dit lui-même si ça a échoué. */
export async function copyText(text) {
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    /* repli ci-dessous */
  }
  try {
    const area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(area);
    return ok;
  } catch {
    return false;
  }
}
