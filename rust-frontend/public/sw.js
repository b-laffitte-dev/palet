// Service worker PWA — CDSMR 79 / Palet en Deux-Sèvres.
//
// Stratégies :
//   - coquille statique (HTML, CSS, manifest, icônes) : précachée à
//     l'installation, puis servie depuis le cache en revalidant en
//     arrière-plan (stale-while-revalidate) ;
//   - /pkg/ (bundle WASM content-hashé, servi "immutable" par nginx) :
//     cache-first, jamais revalidé (l'URL change à chaque build) ;
//   - navigations : network-first, repli sur index.html en cache (hors-ligne) ;
//   - /api/ (GET) : network-first, réponses OK mises en cache, repli sur le
//     cache hors-ligne, sinon 503 JSON au format ApiResponse.
//
// En dev (dx serve, localhost:8081) comme en prod (nginx derrière TLS),
// servi à la racine => scope "/".

// Incrémenter à chaque évolution des assets de la coquille (CSS, icônes) :
// le nom de cache change, l'ancien cache est purgé à l activate et chaque
// client récupère la nouvelle version dès sa visite suivante.
const VERSION = 'v3';
const STATIC_CACHE = `palet-static-${VERSION}`;
const RUNTIME_CACHE = `palet-runtime-${VERSION}`;

// Coquille de l'app. /pkg/ n'y figure pas : les noms de fichiers sont
// content-hashés (scripts/hash-pkg.sh) et inconnus à l'avance — ils sont
// mis en cache au premier chargement via la règle cache-first ci-dessous.
const SHELL = [
  '/',
  '/index.html',
  '/manifest.webmanifest',
  '/styles/design-system.css',
  '/styles/responsive.css',
  '/styles/global.css',
  '/styles/components.css',
  '/styles/compat.css',
  '/styles/homepage.css',
  '/styles/blog.css',
  '/static/favicon.ico',
  '/static/icons/icon.svg',
  '/static/icons/icon-192.png',
  '/static/icons/icon-512.png',
  '/static/icons/icon-maskable-512.png',
  '/static/icons/apple-touch-icon.png',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(STATIC_CACHE)
      .then((cache) => Promise.allSettled(SHELL.map((url) => cache.add(url))))
      .then((results) => {
        for (const r of results) {
          if (r.status === 'rejected') console.warn('SW: précache échoué', r.reason);
        }
      })
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys
          .filter((key) => key.startsWith('palet-') && key !== STATIC_CACHE && key !== RUNTIME_CACHE)
          .map((key) => caches.delete(key))
      ))
      .then(() => self.clients.claim())
  );
});

// Met en cache une copie de la réponse (cache runtime) si elle est OK.
function cachePut(request, response) {
  if (response && response.ok) {
    const copy = response.clone();
    caches.open(RUNTIME_CACHE).then((cache) => cache.put(request, copy));
  }
  return response;
}

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;

  const url = new URL(request.url);
  // Hors origine (ex. appels API cross-origin en dev vers localhost:3000) :
  // pas d'interception, comportement navigateur par défaut.
  if (url.origin !== self.location.origin) return;

  // Navigations (SPA : toutes les routes renvoient index.html via nginx) :
  // network-first pour récupérer le index.html frais (nouveau hash /pkg/
  // après déploiement), repli sur le cache en cas de hors-ligne.
  if (request.mode === 'navigate') {
    event.respondWith(
      fetch(request)
        .then((response) => cachePut(request, response))
        .catch(() =>
          caches.match(request).then((cached) => cached || caches.match('/index.html'))
        )
    );
    return;
  }

  // Bundle WASM content-hashé : immuable, cache-first.
  if (url.pathname.startsWith('/pkg/')) {
    event.respondWith(
      caches.match(request).then(
        (cached) => cached || fetch(request).then((response) => cachePut(request, response))
      )
    );
    return;
  }

  // API : network-first, repli sur la dernière réponse en cache hors-ligne.
  if (url.pathname.startsWith('/api/')) {
    event.respondWith(
      fetch(request)
        .then((response) => cachePut(request, response))
        .catch(() =>
          caches.match(request).then(
            (cached) =>
              cached ||
              new Response(JSON.stringify({ success: false, message: 'Hors ligne' }), {
                status: 503,
                headers: { 'Content-Type': 'application/json' },
              })
          )
        )
    );
    return;
  }

  // Le reste du coquille (styles, icônes, manifest) : stale-while-revalidate.
  // La revalidation réécrit dans STATIC_CACHE — le cache qui sert l'entrée
  // périmée — sinon caches.match (qui interroge STATIC_CACHE en premier,
  // créé avant RUNTIME_CACHE) continuerait de servir l'ancienne version
  // indéfiniment. waitUntil est enregistré de façon synchrone pour garantir
  // que la mise à jour du cache termine avant l'arrêt du SW.
  const fetched = fetch(request).then(async (response) => {
    if (response && response.ok) {
      const cache = await caches.open(STATIC_CACHE);
      await cache.put(request, response.clone());
    }
    return response;
  });
  event.waitUntil(fetched.then(() => undefined));
  event.respondWith(caches.match(request).then((cached) => cached || fetched));
});
