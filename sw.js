/**
 * sw.js: the service worker. It keeps a copy of the app's own files on the
 * device so tenon opens with no network (airplane mode).
 *
 * Project: tenon (fork of paperback).
 *
 * What it stores: only the app's files listed in FILES below. It never stores
 * secrets, PDFs or anything the user typed; the page never hands it any.
 *
 * How updates work: build.sh replaces 8f0a4db9667aaa0a with a fingerprint of the
 * built files. A new build means a new cache name, so the old copy is deleted
 * and the new one fetched the next time the app is opened online.
 *
 * @author Claude (Anthropic), written for and prompted by William Munnich
 * @date Last edited 2026-12-21
 */

/** Name of this build's cache. */
const CACHE = "tenon-8f0a4db9667aaa0a";

/** Every file the app needs. Paths are relative to this file. */
const FILES = [
  "./",
  "index.html",
  "style.css",
  "app.js",
  "icon.svg",
  "manifest.webmanifest",
  "pkg/tenon_web.js",
  "pkg/tenon_web_bg.wasm",
];

// On install: download every file into the cache.
self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(FILES)));
  self.skipWaiting();
});

// On activate: delete caches left by older builds.
self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys().then((names) =>
      Promise.all(names.filter((name) => name !== CACHE).map((name) => caches.delete(name)))
    )
  );
  self.clients.claim();
});

// On every request: answer from the cache; only ask the network for a file
// that is somehow missing from it.
self.addEventListener("fetch", (event) => {
  if (event.request.method !== "GET") return;
  event.respondWith(
    caches.match(event.request, { ignoreSearch: true }).then((cached) => cached || fetch(event.request))
  );
});
