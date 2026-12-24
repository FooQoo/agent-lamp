// Lets the installed app open while the board is stopped: the page then says so
// and connects by itself. The network always comes first, and cards are never stored.
const CACHE = 'page';
const PAGE = ['/', '/board.js', '/icon-64.png', '/icon-180.png'];

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(PAGE)).then(() => self.skipWaiting()));
});
self.addEventListener('activate', (e) => e.waitUntil(self.clients.claim()));
self.addEventListener('fetch', (e) => {
  const { pathname } = new URL(e.request.url);
  if (e.request.method !== 'GET' || !PAGE.includes(pathname)) return;
  e.respondWith((async () => {
    const cache = await caches.open(CACHE);
    try {
      const fresh = await fetch(e.request);
      if (fresh.ok) await cache.put(pathname, fresh.clone());
      return fresh;
    } catch (error) {
      const kept = await cache.match(pathname);
      if (kept) return kept;
      throw error;
    }
  })());
});
