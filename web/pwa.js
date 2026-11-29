/* ────────────────────────────────────────────────────────────────
   Polygone Portal — installation PWA
   Enregistre le service worker et propose l'installation seulement
   quand le navigateur l'autorise. Silencieux ailleurs.
   ──────────────────────────────────────────────────────────────── */

(() => {
  "use strict";

  if ("serviceWorker" in navigator) {
    window.addEventListener("load", () => {
      navigator.serviceWorker.register("./sw.js").catch(() => {
        /* enregistrement impossible : la page reste utilisable en ligne */
      });
    });
  }

  let deferredPrompt = null;
  let button = null;

  function removeButton() {
    if (button && button.parentNode) button.parentNode.removeChild(button);
    button = null;
  }

  function showButton() {
    if (button) return;

    const style = document.createElement("style");
    style.textContent = [
      ".pwa-install{position:fixed;right:16px;bottom:16px;z-index:60;",
      "font:12px/1.4 'JetBrains Mono',ui-monospace,monospace;",
      "color:#e6edf7;background:#131d33;border:1px solid #24304a;",
      "border-radius:8px;padding:9px 13px;cursor:pointer;",
      "box-shadow:0 10px 30px rgba(0,0,0,.2);",
      "transition:border-color 140ms ease,background 140ms ease}",
      ".pwa-install:hover{border-color:#f59e0b;background:#18233c}",
      ".pwa-install:focus-visible{outline:2px solid #f59e0b;outline-offset:2px}",
      "@media (prefers-color-scheme: light){.pwa-install{color:#101828;background:#fff;border-color:#dbe3e9}}",
    ].join("");
    document.head.appendChild(style);

    button = document.createElement("button");
    button.type = "button";
    button.className = "pwa-install";
    button.textContent = "Installer Polygone Portal";
    button.addEventListener("click", async () => {
      if (!deferredPrompt) return;
      deferredPrompt.prompt();
      try {
        await deferredPrompt.userChoice;
      } catch {
        /* choix indisponible : on retire la proposition */
      }
      deferredPrompt = null;
      removeButton();
    });
    document.body.appendChild(button);
  }

  window.addEventListener("beforeinstallprompt", (event) => {
    event.preventDefault();
    deferredPrompt = event;
    showButton();
  });

  window.addEventListener("appinstalled", () => {
    deferredPrompt = null;
    removeButton();
  });
})();
