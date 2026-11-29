/* ────────────────────────────────────────────────────────────────
   Polygone Portal — localisation
   FR par défaut, EN disponible. Le choix reste sur la machine.
   ──────────────────────────────────────────────────────────────── */

const KEY = "polygone.portal.lang";
const SUPPORTED = ["fr", "en"];

const dict = {
  fr: {
    "a11y.skip": "Aller au contenu",
    "a11y.openNav": "Ouvrir la navigation",
    "a11y.closeNav": "Fermer la navigation",
    "a11y.refresh": "Actualiser les données",
    "a11y.theme": "Changer de thème",
    "nav.home": "Accueil",
    "nav.favorites": "Favoris",
    "nav.services": "Services",
    "nav.settings": "Paramètres",
    "nav.tools": "Outils",
    "nav.network": "Réseau",
    "nav.activity": "Activité",
    "nav.compute": "Compute",
    "conn.connecting": "Connexion…",
    "conn.local": "Gateway locale · loopback par défaut",
    "conn.online": "Gateway joignable",
    "conn.down": "Gateway injoignable",
    "foot.local": "Vos données restent sur cette machine.",
    "foot.site": "Site public",
    "action.cancel": "Annuler",
    "action.confirm": "Confirmer",
    "action.close": "Fermer",
    "action.copy": "Copier",
    "action.copied": "Copié",
    "action.copyFailed": "Copie impossible",
  },
  en: {
    "a11y.skip": "Skip to content",
    "a11y.openNav": "Open navigation",
    "a11y.closeNav": "Close navigation",
    "a11y.refresh": "Refresh data",
    "a11y.theme": "Change theme",
    "nav.home": "Home",
    "nav.favorites": "Favorites",
    "nav.services": "Services",
    "nav.settings": "Settings",
    "nav.tools": "Tools",
    "nav.network": "Network",
    "nav.activity": "Activity",
    "nav.compute": "Compute",
    "conn.connecting": "Connecting…",
    "conn.local": "Local gateway · loopback only",
    "conn.online": "Gateway reachable",
    "conn.down": "Gateway unreachable",
    "foot.local": "Your data stays on this machine.",
    "foot.site": "Public site",
    "action.cancel": "Cancel",
    "action.confirm": "Confirm",
    "action.close": "Close",
    "action.copy": "Copy",
    "action.copied": "Copied",
    "action.copyFailed": "Copy failed",
  },
};

function stored() {
  try {
    const value = localStorage.getItem(KEY);
    return SUPPORTED.includes(value) ? value : null;
  } catch {
    return null;
  }
}

let current = stored() || (navigator.language && navigator.language.startsWith("en") ? "en" : "fr");

export function getLang() {
  return current;
}

export function setLang(next) {
  if (!SUPPORTED.includes(next)) return current;
  current = next;
  try {
    localStorage.setItem(KEY, next);
  } catch {
    /* préférence de session seulement */
  }
  document.documentElement.lang = next;
  return current;
}

export function t(key) {
  return (dict[current] && dict[current][key]) || dict.fr[key] || key;
}

/** Choisit la variante linguistique d'un texte de contenu. */
export function pick(value) {
  if (value == null) return "";
  if (typeof value === "string") return value;
  return value[current] || value.fr || value.en || "";
}

/** Applique les libellés statiques de la coque. */
export function applyStatic(root = document) {
  for (const node of root.querySelectorAll("[data-i18n]")) {
    node.textContent = t(node.dataset.i18n);
  }
  for (const node of root.querySelectorAll("[data-i18n-aria]")) {
    node.setAttribute("aria-label", t(node.dataset.i18nAria));
  }
  for (const node of root.querySelectorAll("[data-i18n-title]")) {
    node.setAttribute("title", t(node.dataset.i18nTitle));
  }
  document.documentElement.lang = current;
}

export const LANGUAGES = SUPPORTED;
