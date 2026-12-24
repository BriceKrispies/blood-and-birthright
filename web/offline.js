// Keeps every file of one build, so the game plays without a connection after the first load.
// The build script fills in the version and the file list.
const VERSION = "__VERSION__";
const FILES = __FILES__;
const NAME = `blood-and-birthright-${VERSION}`;

self.addEventListener("install", e => e.waitUntil(
  caches.open(NAME).then(c => c.addAll(FILES.map(f => new Request(f, { cache: "no-cache" })))),
));

// Old files go only once no open page uses them, so a running game never mixes two builds.
self.addEventListener("activate", e => e.waitUntil((async () => {
  for (const k of await caches.keys()) {
    if (k.startsWith("blood-and-birthright-") && k !== NAME) await caches.delete(k);
  }
  await self.clients.claim();
})()));

self.addEventListener("fetch", e => {
  if (e.request.method !== "GET") return;
  e.respondWith(caches.open(NAME)
    .then(c => c.match(e.request, { ignoreSearch: true }))
    .then(hit => hit ?? fetch(e.request)));
});
