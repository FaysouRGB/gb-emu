const CACHE = "faysourgb-v1";

const FILES = [
    "./",
    "index.html",
    "index.js",
    "dist/styles.css",
    "pkg/gb_emu.js",
    "pkg/gb_emu_bg.wasm",
    "fonts/Silkscreen-Regular.ttf",
    "manifest.webmanifest",
    "favicon.png",
    "icon.svg",
    "icon-192.png",
    "icon-512.png",
    "games/games.json",
    "games/tobu-tobu-girl/cover.png",
    "games/tobu-tobu-girl/tobu.gb",
];

self.addEventListener("install", (event) => {
    event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(FILES)));
    self.skipWaiting();
});

self.addEventListener("activate", (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
            .then(() => self.clients.claim()),
    );
});

self.addEventListener("fetch", (event) => {
    const { request } = event;
    if (new URL(request.url).pathname.startsWith("/api/")) return;
    if (request.method !== "GET" || new URL(request.url).origin !== location.origin) return;

    event.respondWith(
        fetch(request)
            .then((response) => {
                if (response.ok) {
                    const copy = response.clone();
                    caches.open(CACHE).then((cache) => cache.put(request, copy));
                }
                return response;
            })
            .catch(() => caches.match(request)),
    );
});
