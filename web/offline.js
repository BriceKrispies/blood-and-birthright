// Keeps the files of one build, so the game plays without a connection. The program is kept at once, the rest as it
// is used, and what is still missing when the page asks for it: after play has begun, one file at a time.
// The build script fills in the version and the file list.
const VERSION = "__VERSION__";
const FILES = __FILES__;
const NAME = `blood-and-birthright-${VERSION}`;

const fresh = f => new Request(f, { cache: "no-cache" });

self.addEventListener("install", e => e.waitUntil(
  caches.open(NAME).then(c => c.addAll(FILES.filter(f => !f.startsWith("assets/")).map(fresh))),
));

// Old files go only once no open page uses them, so a running game never mixes two builds.
self.addEventListener("activate", e => e.waitUntil((async () => {
  for (const k of await caches.keys()) {
    if (k.startsWith("blood-and-birthright-") && k !== NAME) await caches.delete(k);
  }
  await self.clients.claim();
})()));

self.addEventListener("fetch", e => {
  if (e.request.method !== "GET" || !e.request.url.startsWith(self.registration.scope)) return;
  e.respondWith((async () => {
    const c = await caches.open(NAME);
    const hit = await c.match(e.request, { ignoreSearch: true });
    if (hit) return hit;
    const answer = await fetch(e.request);
    if (answer.status === 200) e.waitUntil(c.put(e.request, answer.clone()).catch(() => {}));
    return answer;
  })());
});

// "all", or a list of addresses that the page loaded before this worker was there.
self.addEventListener("message", e => e.waitUntil((async () => {
  const c = await caches.open(NAME);
  for (const f of FILES) {
    const url = new URL(f, self.registration.scope).href;
    if (e.data !== "all" && !e.data.includes(url)) continue;
    if (await c.match(url)) continue;
    const answer = await fetch(fresh(url));
    if (answer.ok) await c.put(url, answer);
  }
})()));
