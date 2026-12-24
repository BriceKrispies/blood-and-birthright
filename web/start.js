// Loads the game, shows progress, offers full screen on phones and keeps the files for offline play.
import init from "./blood_and_birthright.js";

const $ = id => document.getElementById(id);
const MODULE = "blood_and_birthright_bg.wasm";

/** Fetches the program while filling the bar. `size.json` holds its unpacked size, as servers may compress it. */
async function program() {
  const size = await fetch("size.json").then(r => r.json()).catch(() => 0);
  const response = await fetch(MODULE);
  if (!response.ok) throw new Error(`the game file is missing (${response.status})`);
  let read = 0;
  const counted = response.body.pipeThrough(new TransformStream({
    transform(chunk, out) {
      read += chunk.byteLength;
      if (size) $("bar").firstElementChild.style.width = `${Math.min(100, 100 * read / size)}%`;
      out.enqueue(chunk);
    },
  }));
  return new Response(counted, { headers: { "content-type": "application/wasm" } });
}

async function begin(fullscreen) {
  $("cover").hidden = true;
  $("game").focus();
  if (!fullscreen) return;
  try {
    await document.documentElement.requestFullscreen({ navigationUI: "hide" });
    await screen.orientation.lock("landscape");
  } catch { /* Not every browser allows either. The turn message covers the rest. */ }
}

/** The program stopped, most often because the phone took the graphics back. Loading again goes on from the save. */
function stopped() {
  $("notice").textContent = "The picture was lost. Your story is kept.";
  $("bar").hidden = true;
  $("choices").hidden = false;
  $("full").textContent = "Go on";
  $("full").onclick = () => location.reload();
  $("plain").hidden = true;
  $("cover").hidden = false;
}
const fatal = e => { if (e instanceof WebAssembly.RuntimeError) stopped(); };
addEventListener("error", e => fatal(e.error));
addEventListener("unhandledrejection", e => fatal(e.reason));

try {
  await init({ module_or_path: program() });
  const installed = matchMedia("(display-mode: fullscreen), (display-mode: standalone)").matches;
  if (matchMedia("(pointer: coarse)").matches && document.fullscreenEnabled && !installed) {
    $("notice").textContent = "";
    $("bar").hidden = true;
    $("choices").hidden = false;
    $("full").onclick = () => begin(true);
    $("plain").onclick = () => begin(false);
  } else {
    begin(false);
  }
} catch (e) {
  $("notice").textContent = `The game could not start: ${e.message ?? e}`;
}

/** Keeps the game for offline play, once play has settled. On mobile data only what has been loaded anyway. */
async function keep() {
  await navigator.serviceWorker.register("offline.js");
  const { active } = await navigator.serviceWorker.ready;
  await new Promise(go => setTimeout(go, 40_000));
  const net = navigator.connection;
  const sparing = net?.saveData || net?.type === "cellular";
  active.postMessage(sparing ? performance.getEntriesByType("resource").map(r => r.name) : "all");
}
if (navigator.serviceWorker) {
  keep().catch(e => console.warn("Offline play is unavailable:", e));
}
