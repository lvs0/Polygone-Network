/* ────────────────────────────────────────────────────────────────
   Polygone Portal — service worker
   Coque applicative en cache-first ; l'API n'est jamais mise en
   cache. Une page hors-ligne nomme l'absence de gateway au lieu
   d'afficher des données périmées comme si elles étaient vivantes.
   ──────────────────────────────────────────────────────────────── */

const VERSION = "polygone-v5";
const CACHE = `polygone-shell-${VERSION}`;

const SHELL = [
  "./index.html",
  "./portal.html",
  "./offline.html",
  "./portal/portal.css",
  "./portal/api.js",
  "./portal/i18n.js",
  "./portal/views.js",
  "./portal/app.js",
  "./pwa.js",
  "./manifest.webmanifest",
  "./icon.svg",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE);
      // Un fichier manquant ne doit pas faire échouer toute l'installation.
      await Promise.all(
        SHELL.map((url) =>
          cache.add(url).catch(() => {
            /* fichier absent : ignoré, la coque reste utilisable */
          }),
        ),
      );
      await self.skipWaiting();
    })(),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const names = await caches.keys();
      await Promise.all(
        names
          .filter((name) => name.startsWith("polygone-shell-") && name !== CACHE)
          .map((name) => caches.delete(name)),
      );
      await self.clients.claim();
    })(),
  );
});

function isApiRequest(url) {
  return url.pathname.startsWith("/api/") || url.pathname.includes("/api/v1/");
}

function isShellAsset(url) {
  return SHELL.some((entry) => url.pathname.endsWith(entry.replace("./", "/")));
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;

  const url = new URL(request.url);

  // Hors origine : on ne s'interpose pas.
  if (url.origin !== self.location.origin) return;

  // L'API n'est jamais servie depuis le cache.
  if (isApiRequest(url)) return;

  // Navigation : réseau d'abord, coque ensuite, page hors-ligne en dernier.
  if (request.mode === "navigate") {
    event.respondWith(
      (async () => {
        try {
          return await fetch(request);
        } catch {
          const cache = await caches.open(CACHE);
          const cached =
            (await cache.match(request)) ||
            (await cache.match("./portal.html")) ||
            (await cache.match("./index.html"));
          return cached || (await cache.match("./offline.html"));
        }
      })(),
    );
    return;
  }

  // Ressources de la coque : cache d'abord, puis réseau (et mise en cache).
  if (isShellAsset(url)) {
    event.respondWith(
      (async () => {
        const cache = await caches.open(CACHE);
        const cached = await cache.match(request);
        if (cached) return cached;
        try {
          const response = await fetch(request);
          if (response.ok) cache.put(request, response.clone());
          return response;
        } catch {
          return new Response("", { status: 504, statusText: "Hors-ligne" });
        }
      })(),
    );
    return;
  }

  // Reste des ressources statiques de même origine : réseau d'abord.
  event.respondWith(
    (async () => {
      const cache = await caches.open(CACHE);
      try {
        const response = await fetch(request);
        if (response.ok) cache.put(request, response.clone());
        return response;
      } catch {
        const cached = await cache.match(request);
        if (cached) return cached;
        return new Response("", { status: 504, statusText: "Hors-ligne" });
      }
    })(),
  );
});
