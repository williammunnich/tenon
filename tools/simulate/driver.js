/*
 * driver.js: operates the real tenon page like a person would, for the
 * device simulations. The test server (server.py) adds this script to the page
 * when the address contains "?sim=NAME". It is never part of the published app.
 *
 * Project: tenon (fork of paperback).
 *
 * Address parameters:
 *   sim   which role or scenario set to play (see SIMS at the bottom)
 *   run   a name shared by the browsers of one simulated meeting
 *   dev   a label for this "device", for the report
 *
 * How devices talk: through the server's /_sim/put and /_sim/get addresses,
 * which stand in for "one phone's camera looking at another phone's screen"
 * and for "a person carrying a printed page".
 *
 * Every check is recorded as {name, ok, note}. ok=false means the app did
 * something a user would be hurt or confused by; the note says what happened.
 * At the end everything is posted to /_sim/report.
 *
 * @author Claude (Anthropic), written for and prompted by William Munnich
 * @date Last edited 2026-12-21
 */

const PARAMS = new URLSearchParams(location.search);
const SIM = PARAMS.get("sim");
const RUN = PARAMS.get("run") || "run";
const DEV = PARAMS.get("dev") || "device";

/** @type {{name: string, ok: boolean, note: string}[]} */
const results = [];

/**
 * Shorthand for document.getElementById.
 * @param {string} id - Element id.
 * @returns {HTMLElement} The element.
 */
const $ = (id) => document.getElementById(id);

/**
 * Waits.
 * @param {number} ms - Milliseconds.
 * @returns {Promise<void>}
 */
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/**
 * Records one check.
 * @param {string} name - What was checked.
 * @param {boolean} ok - Whether the app behaved well.
 * @param {string} [note] - What was seen.
 * @returns {void}
 */
function rec(name, ok, note = "") {
  results.push({ name, ok: !!ok, note: String(note).slice(0, 400) });
}

/**
 * Waits until a test returns something truthy.
 * @param {function(): *} test - Called every 100 ms.
 * @param {number} [ms] - Give up after this long.
 * @returns {Promise<*>} The truthy value, or null on timeout.
 */
async function waitFor(test, ms = 20000) {
  const start = Date.now();
  while (Date.now() - start < ms) {
    const value = test();
    if (value) return value;
    await sleep(100);
  }
  return null;
}

/**
 * Stores something on the server for another device.
 * @param {string} key - Its name.
 * @param {Blob|string|Uint8Array} body - The content.
 * @returns {Promise<void>}
 */
async function put(key, body) {
  await fetch("/_sim/put/" + RUN + "/" + key, { method: "POST", body });
}

/**
 * Fetches something another device stored, waiting until it is there.
 * @param {string} path - For example "get/RUN/name" without the run: "get", "page" or "words", then the name.
 * @param {string} key - The item's name.
 * @param {string} [query] - Extra query text such as "?dpi=200".
 * @returns {Promise<Response>} The response.
 * @throws {Error} After 90 seconds without the item.
 */
async function take(path, key, query = "") {
  const start = Date.now();
  while (Date.now() - start < 90000) {
    const response = await fetch("/_sim/" + path + "/" + RUN + "/" + key + query);
    if (response.ok) return response;
    await sleep(500);
  }
  throw new Error("timed out waiting for " + key);
}

/** The app's WebAssembly module (the same copy the page uses). */
let wasm = null;

/** PDFs the app "saved" during this run: file name -> Blob. */
const saved = new Map();

/**
 * Catches the app's file saves so no real download happens: remembers the
 * Blob the app hands to URL.createObjectURL and the file name of the link it
 * then clicks.
 * @returns {void}
 */
function catchSaves() {
  let last = null;
  const original = URL.createObjectURL.bind(URL);
  URL.createObjectURL = (blob) => {
    last = blob;
    return original(blob);
  };
  HTMLAnchorElement.prototype.click = function () {
    if (this.download && last) {
      saved.set(this.download, last);
      last = null;
    }
  };
}

/**
 * Opens one of the app's sections.
 * @param {string} name - "split", "receive", "recover", "how" or "check".
 * @returns {void}
 */
function tab(name) {
  document.querySelector('[data-tab="' + name + '"]').click();
}

/**
 * Types into a field the way the page expects (value plus an input event).
 * @param {HTMLElement} field - The input or textarea.
 * @param {string} value - The text.
 * @returns {void}
 */
function type(field, value) {
  field.value = value;
  field.dispatchEvent(new Event("input", { bubbles: true }));
}

/**
 * Draws a QR code for a text as a PNG picture, optionally damaged, to stand
 * in for a photo of a screen or page.
 * @param {string} text - The QR content.
 * @param {object} [how] - size (pixels), blur (pixels), rotate (degrees),
 *   contrast (0..1), crop (fraction cut off the right), jpeg (quality 0..1), noise (0..255),
 *   keystone (0..1: photographed at an angle, far edge this much narrower),
 *   glare (0..1: a bright spot of this strength), shadow (0..1: one half this much darker).
 * @returns {Promise<Blob>} The picture.
 */
async function qrPicture(text, how = {}) {
  const size = how.size || 900;
  const image = new Image();
  await new Promise((resolve, reject) => {
    image.onload = resolve;
    image.onerror = reject;
    image.src = "data:image/svg+xml;base64," + btoa(wasm.qr_svg(text));
  });
  const canvas = document.createElement("canvas");
  canvas.width = size * 1.3;
  canvas.height = size * 1.3;
  const context = canvas.getContext("2d");
  context.fillStyle = how.contrast ? "#b8b8b8" : "#ffffff";
  context.fillRect(0, 0, canvas.width, canvas.height);
  if (how.blur) context.filter = "blur(" + how.blur + "px)";
  context.translate(canvas.width / 2, canvas.height / 2);
  context.rotate(((how.rotate || 0) * Math.PI) / 180);
  if (how.contrast) context.globalAlpha = how.contrast;
  context.drawImage(image, -size / 2, -size / 2, size, size);
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.filter = "none";
  context.globalAlpha = 1;
  if (how.noise) {
    const pixels = context.getImageData(0, 0, canvas.width, canvas.height);
    for (let i = 0; i < pixels.data.length; i += 4) {
      const shift = (Math.random() - 0.5) * 2 * how.noise;
      pixels.data[i] += shift;
      pixels.data[i + 1] += shift;
      pixels.data[i + 2] += shift;
    }
    context.putImageData(pixels, 0, 0);
  }
  if (how.glare) {
    // A lamp reflected in a glossy page or a phone screen.
    const spot = context.createRadialGradient(canvas.width * 0.42, canvas.height * 0.4, 0, canvas.width * 0.42, canvas.height * 0.4, size * 0.3);
    spot.addColorStop(0, "rgba(255,255,255," + how.glare + ")");
    spot.addColorStop(1, "rgba(255,255,255,0)");
    context.fillStyle = spot;
    context.fillRect(0, 0, canvas.width, canvas.height);
  }
  if (how.shadow) {
    // A hand or the phone itself shading half of the page.
    context.fillStyle = "rgba(0,0,0," + how.shadow + ")";
    context.fillRect(0, 0, canvas.width * 0.55, canvas.height);
  }
  let out = canvas;
  if (how.keystone) {
    // Photographed at an angle: each row is drawn narrower towards the top,
    // and rows near the top are squeezed together.
    out = document.createElement("canvas");
    out.width = canvas.width;
    out.height = canvas.height;
    const target = out.getContext("2d");
    target.fillStyle = "#ffffff";
    target.fillRect(0, 0, out.width, out.height);
    let y = 0;
    for (let row = 0; row < canvas.height; row++) {
      const depth = 1 - row / canvas.height; // 1 at the far (top) edge
      const scale = 1 - how.keystone * depth;
      target.drawImage(canvas, 0, row, canvas.width, 1, (canvas.width * (1 - scale)) / 2, y, canvas.width * scale, scale + 0.5);
      y += scale;
    }
  }
  if (how.crop) {
    const whole = out;
    out = document.createElement("canvas");
    out.width = whole.width * (1 - how.crop);
    out.height = whole.height;
    out.getContext("2d").drawImage(whole, 0, 0);
  }
  return new Promise((resolve) => out.toBlob(resolve, how.jpeg ? "image/jpeg" : "image/png", how.jpeg));
}

/**
 * Turns the QR code currently shown full-screen by the app into a picture.
 * @returns {Promise<{text: string, blob: Blob}>} The code's text and its picture.
 */
async function overlayPicture() {
  await waitFor(() => !$("overlay").hidden && document.querySelector("#overlay-qr svg"));
  const xml = new XMLSerializer().serializeToString(document.querySelector("#overlay-qr svg"));
  const image = new Image();
  await new Promise((resolve, reject) => {
    image.onload = resolve;
    image.onerror = reject;
    image.src = "data:image/svg+xml;base64," + btoa(xml);
  });
  const canvas = document.createElement("canvas");
  canvas.width = 1200;
  canvas.height = 1200;
  const context = canvas.getContext("2d");
  context.fillStyle = "#fff";
  context.fillRect(0, 0, 1200, 1200);
  context.drawImage(image, 100, 100, 1000, 1000);
  const pixels = context.getImageData(0, 0, 1200, 1200);
  const text = JSON.parse(wasm.scan_rgba(pixels.data, 1200, 1200))[0] || "";
  const blob = await new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
  return { text, blob };
}

/**
 * Gives a picture to one of the app's scanners through its "Use a photo" input.
 * @param {string} scanner - Id of the scanner's container, e.g. "recover-scanner".
 * @param {Blob} blob - The picture.
 * @param {number} [wait] - Milliseconds to let the app read it.
 * @returns {Promise<string>} The scanner's note text afterwards ("" if a code was read).
 */
async function photo(scanner, blob, wait = 3500) {
  const input = document.querySelector("#" + scanner + ' input[type="file"]');
  const transfer = new DataTransfer();
  transfer.items.add(new File([blob], "photo.png", { type: blob.type || "image/png" }));
  input.files = transfer.files;
  input.dispatchEvent(new Event("change", { bubbles: true }));
  await sleep(wait);
  return document.querySelector("#" + scanner + " p.hint").textContent;
}

/**
 * Pastes text into Recover's "paste the text instead" box and adds it.
 * @param {string} text - The text.
 * @returns {{message: string, error: string}} What the app then says.
 */
function paste(text) {
  type($("recover-paste"), text);
  $("recover-paste-button").click();
  return { message: $("recover-message").textContent, error: $("recover-error").textContent };
}

/**
 * Reads Recover's state off the screen.
 * @returns {{status: string[], locked: number, ready: boolean, error: string, message: string}}
 */
function recoverState() {
  return {
    status: [...document.querySelectorAll("#recover-status li")].map((item) => item.textContent),
    locked: document.querySelectorAll("#recover-locked details").length,
    ready: !$("recover-button").disabled,
    error: $("recover-error").textContent,
    message: $("recover-message").textContent,
  };
}

/**
 * Types codewords into the first waiting shard box and taps Unlock.
 * @param {string} words - What to type.
 * @returns {{unlocked: boolean, error: string}} Whether the box went away, and its error text.
 */
function unlockFirst(words) {
  const box = document.querySelector("#recover-locked details");
  if (!box) return { unlocked: false, error: "(no shard is waiting)" };
  const before = document.querySelectorAll("#recover-locked details").length;
  type(box.querySelector("textarea"), words);
  box.querySelector("button").click();
  const after = document.querySelectorAll("#recover-locked details").length;
  const still = document.querySelector("#recover-locked details p.error");
  return { unlocked: after < before, error: after < before || !still ? "" : still.textContent };
}

/**
 * Empties Recover.
 * @returns {void}
 */
function forgetRecover() {
  const button = $("forget-recover");
  button.click();
  // Where the app asks for a second tap, its label says "Tap again".
  if (/again/i.test(button.textContent)) button.click();
}

/**
 * Empties Split, tapping twice if the app asks for confirmation.
 * @returns {void}
 */
function forgetSplit() {
  $("forget-split").click();
  if (/again/i.test($("forget-split").textContent)) $("forget-split").click();
}

/**
 * Fills in Split and taps "Split the secret".
 * @param {string} secret - The secret text.
 * @param {number|string} shards - "Shards to make".
 * @param {number|string} quorum - "Needed to recover".
 * @param {number|string} [glass] - Break-glass copies.
 * @returns {Promise<{ok: boolean, error: string, id: string}>} Result as shown.
 */
async function doSplit(secret, shards, quorum, glass = 0) {
  tab("split");
  if (!$("split-result").hidden) forgetSplit();
  type($("secret-input"), secret);
  type($("shard-count"), String(shards));
  type($("quorum-size"), String(quorum));
  type($("glass-count"), String(glass));
  $("split-button").click();
  await waitFor(() => !$("split-result").hidden || $("split-error").textContent, 60000);
  return {
    ok: !$("split-result").hidden,
    error: $("split-error").textContent,
    id: $("result-id").textContent,
  };
}

/* ------------------------------------------------------------------ */
/* Roles of the cross-device meeting                                   */
/* ------------------------------------------------------------------ */

/**
 * The person who splits: makes a secret together, splits 2-of-3 with one
 * break-glass copy, saves every PDF and shows a hand-off code for shard 1.
 * @returns {Promise<void>}
 */
async function dealer() {
  tab("split");
  $("generate-box").open = true;
  type($("entropy-text"), "dice 5 2 6 6 1 3 from " + DEV);
  $("generate-button").click();
  const secret = $("secret-input").value;
  rec("made a 43-character secret from typed randomness", secret.length === 43, secret.length + " characters");

  type($("shard-count"), "3");
  type($("quorum-size"), "2");
  type($("glass-count"), "1");
  $("split-button").click();
  await waitFor(() => !$("split-result").hidden, 60000);
  rec("split finished and shows the green verification", $("verify-result").className.includes("ok"),
    $("verify-headline").textContent);

  const buttons = [...document.querySelectorAll("#split-result button")].filter((b) => b.textContent.startsWith("Save PDF"));
  const names = ["main.pdf", "shard1.pdf", "shard2.pdf", "shard3.pdf", "glass-main.pdf", "glass-shard.pdf"];
  rec("six PDFs are offered (main, 3 shards, break-glass main and shard)", buttons.length === 6, buttons.length + " Save buttons");
  for (let i = 0; i < buttons.length; i++) {
    saved.clear();
    buttons[i].click();
    await waitFor(() => saved.size === 1, 5000);
    const blob = [...saved.values()][0];
    if (blob) await put(names[i], blob);
  }

  const handoff = [...document.querySelectorAll("#result-list button")].filter((b) => b.textContent === "Hand off by QR")[1];
  handoff.click();
  const code = await overlayPicture();
  rec("hand-off code for shard 1 is shown and readable", code.text.startsWith("TENON1 S "), code.text.slice(0, 20));
  await put("air-handoff1.png", code.blob);
  $("overlay-close").click();
  await put("truth.txt", secret);
}

/**
 * A shard holder with their own device: scans the hand-off code and keeps
 * the PDF their device builds.
 * @returns {Promise<void>}
 */
async function holder() {
  tab("receive");
  const picture = await (await take("get", "air-handoff1.png")).blob();
  await photo("receive-scanner", picture);
  const item = await waitFor(() => document.querySelector("#receive-list li"), 10000);
  rec("received key shard from the other device's screen", !!item, $("receive-status").textContent + " " + $("receive-error").textContent);
  if (!item) return;
  saved.clear();
  item.querySelector("button").click();
  await waitFor(() => saved.size === 1, 5000);
  const blob = [...saved.values()][0];
  rec("the received key shard can be saved as a PDF", !!blob && blob.size > 10000, blob ? blob.size + " bytes" : "nothing saved");
  if (blob) await put("holder-shard1.pdf", blob);
}

/**
 * Recovery on a third device, from "paper": pictures of the printed pages
 * (shard 1 as built by the holder's device, shard 3 and the main document as
 * built by the dealer's), with the codewords read off the pages.
 * Then the break-glass holder recovers alone.
 * @returns {Promise<void>}
 */
async function recoverer() {
  const truth = await (await take("get", "truth.txt")).text();
  tab("recover");
  const pages = ["main.pdf", "holder-shard1.pdf", "shard3.pdf"];
  for (const name of pages) {
    await photo("recover-scanner", await (await take("page", name, "?dpi=200")).blob());
  }
  let state = recoverState();
  rec("main document and two key shards read from page pictures", state.locked === 2 && /complete/.test(state.status.join(" ")),
    JSON.stringify(state.status) + " locked=" + state.locked + " " + state.error);
  const wordSets = [await (await take("words", "holder-shard1.pdf")).text(), await (await take("words", "shard3.pdf")).text()];
  // The boxes are in scan order; try both sets on each (a person matches them by checksum).
  const tries = [];
  for (let round = 0; round < 2; round++) {
    for (const words of wordSets) {
      const result = unlockFirst(words);
      tries.push(result.unlocked ? "unlocked" : words.split(" ").length + " words: " + result.error);
      if (result.unlocked) break;
    }
  }
  state = recoverState();
  $("recover-button").click();
  await sleep(300);
  rec("two owners recover exactly the dealer's secret", $("recover-output").value === truth,
    "ready=" + state.ready + " " + $("recover-error").textContent + " tries: " + tries.join(" / "));

  forgetRecover();
  for (const name of ["glass-main.pdf", "glass-shard.pdf"]) {
    await photo("recover-scanner", await (await take("page", name, "?dpi=200")).blob());
  }
  unlockFirst(await (await take("words", "glass-shard.pdf")).text());
  $("recover-button").click();
  await sleep(300);
  rec("the break-glass holder alone recovers the same secret", $("recover-output").value === truth, $("recover-error").textContent);
}

/* ------------------------------------------------------------------ */
/* Failure and misuse scenarios, all on one device                     */
/* ------------------------------------------------------------------ */

/**
 * Makes a backup directly with the WebAssembly code and returns what is
 * printed on its pages, for tests that need known inputs.
 * @param {string} secret - The secret.
 * @param {number} quorum - Shards needed.
 * @param {number} shards - Shards made.
 * @returns {{main: string[], shards: {payload: string, words: string}[]}} Page contents.
 */
function knownBackup(secret, quorum, shards) {
  const set = new wasm.BackupSet(new TextEncoder().encode(secret), quorum, shards, false);
  const main = JSON.parse(set.main_handoff()).map((code) => code.split(" ")[2]);
  const list = [];
  for (let i = 0; i < shards; i++) {
    const fields = set.shard_handoff(i).split(" ");
    list.push({ payload: fields[2], words: fields.slice(3).join(" ") });
  }
  set.free();
  return { main, shards: list };
}

/**
 * Group sizes: valid ones must work end to end (through the app's own
 * verification); invalid ones must be refused with a clear sentence.
 * @returns {Promise<void>}
 */
async function groupSizes() {
  for (const [quorum, shards, glass] of [[1, 1, 0], [2, 2, 0], [1, 3, 0], [3, 5, 2], [5, 7, 0], [10, 10, 0], [2, 32, 0]]) {
    const result = await doSplit("size test", shards, quorum, glass);
    const verified = result.ok && $("verify-result").className.includes("ok");
    rec("split " + quorum + "-of-" + shards + (glass ? " with " + glass + " break-glass" : "") + " works and verifies", verified,
      result.error || $("verify-headline").textContent);
  }
  const bad = [["needed more than made", 3, 5, 0], ["zero shards", 0, 0, 0], ["33 shards", 33, 2, 0], ["empty numbers", "", "", 0],
    ["decimal numbers", 2.5, 1.5, 0], ["negative", 3, -1, 0], ["9 break-glass copies", 3, 2, 9], ["letters", "three", "two", 0]];
  for (const [label, shards, quorum, glass] of bad) {
    const result = await doSplit("size test", shards, quorum, glass);
    rec("bad numbers refused with a sentence: " + label, !result.ok && result.error.length > 10,
      result.ok ? "ACCEPTED, made " + $("result-total").textContent + " shards, needs " + $("result-quorum").textContent : result.error);
  }
  let result = await doSplit("", 3, 2);
  rec("empty secret refused with a sentence", !result.ok && result.error.length > 5, result.error);
  result = await doSplit("x".repeat(5000), 3, 2);
  rec("oversized secret refused with a sentence", !result.ok && result.error.length > 5, result.error);
  result = await doSplit("pass w\u00f6rd \ud83d\udd11 with spaces  ", 3, 2);
  rec("secret with accents, emoji and trailing spaces splits and verifies", result.ok && $("verify-result").className.includes("ok"), result.error);
  forgetSplit();
}

/**
 * Manual entry mistakes in Recover.
 * @returns {Promise<void>}
 */
async function manualEntry() {
  const backup = knownBackup("manual entry secret", 2, 3);
  const other = knownBackup("another backup", 2, 3);
  const shard = backup.shards[0];
  tab("recover");

  /** Starts a fresh recovery holding the main document and shard 1, locked. */
  const fresh = () => {
    forgetRecover();
    paste(backup.main[0]);
    paste(shard.payload);
  };

  // Formatting a careful person might use: all should be accepted.
  const words = shard.words.split(" ");
  const forgiving = {
    "exact words": shard.words,
    "CAPITALS": shard.words.toUpperCase(),
    "Capitalised Words": words.map((w) => w[0].toUpperCase() + w.slice(1)).join(" "),
    "one word per line": words.join("\n"),
    "extra spaces and tabs": "  " + words.join("   \t ") + "  ",
    "numbered list": words.map((w, i) => i + 1 + ". " + w).join("\n"),
    "commas": words.join(", "),
    "five per line as printed": words.map((w, i) => w + ((i + 1) % 5 ? " " : "\n")).join(""),
  };
  for (const [label, text] of Object.entries(forgiving)) {
    fresh();
    const result = unlockFirst(text);
    rec("codewords accepted when typed as: " + label, result.unlocked, result.error);
  }

  // Real mistakes: must be refused, and the message should help find the mistake.
  const typo = words.slice();
  // "q" in place of the last letter never makes another real codeword (no
  // codeword ends in q); a slip that does make a real word is the "swapped" case below.
  typo[7] = typo[7].slice(0, -1) + "q";
  const swapped = words.slice();
  [swapped[3], swapped[4]] = [swapped[4], swapped[3]];
  const mistakes = {
    "one misspelled word": [typo.join(" "), new RegExp(typo[7] + "|word 8|8th", "i")],
    "two words swapped": [swapped.join(" "), /order|check|swap|wrong/i],
    "last word missing (23 words)": [words.slice(0, 23).join(" "), /23|24/],
    "one word twice (25 words)": [words.concat(words[0]).join(" "), /25|24/],
    "the codewords of another shard": [backup.shards[1].words, /another|different|other shard|do not (fit|match|belong)|not the codewords/i],
    "nothing typed": ["", /type|enter|empty|24/i],
  };
  for (const [label, [text, helpful]] of Object.entries(mistakes)) {
    fresh();
    const result = unlockFirst(text);
    rec("codeword mistake refused: " + label, !result.unlocked, result.unlocked ? "ACCEPTED" : result.error);
    rec("...and the message helps find it: " + label, !result.unlocked && helpful.test(result.error), result.error);
  }
  fresh();
  unlockFirst(typo.join(" "));
  const retry = unlockFirst(shard.words);
  rec("after a wrong try, the right codewords still work", retry.unlocked, retry.error);

  // Pasted code text.
  const digits = shard.payload;
  const pastes = {
    "exact text": [digits, true],
    "with a space every 4 digits": [digits.replace(/(.{4})/g, "$1 "), true],
    "with line breaks": [digits.replace(/(.{60})/g, "$1\n"), true],
    "with spaces around": ["  " + digits + "\n", true],
    "one digit changed": [digits.slice(0, 50) + ((+digits[50] + 1) % 10) + digits.slice(51), false],
    "cut short": [digits.slice(0, 200), false],
    "a web address": ["https://example.com/abc", false],
    "the whole hand-off code": ["TENON1 S " + digits + " " + shard.words, true],
  };
  for (const [label, [text, shouldWork]] of Object.entries(pastes)) {
    forgetRecover();
    paste(backup.main[0]);
    const result = paste(text);
    const state = recoverState();
    const took = state.locked === 1 || /unlocked: 1/.test(state.status.join(" "));
    rec("pasted shard text, " + label + ": " + (shouldWork ? "accepted" : "refused with a sentence"),
      shouldWork ? took : !took && result.error.length > 10, result.error || result.message || JSON.stringify(state.status));
  }

  // Misunderstandings about which pages go together.
  forgetRecover();
  paste(backup.main[0]);
  let result = paste(other.shards[0].payload);
  let state = recoverState();
  const unlockForeign = state.locked ? unlockFirst(other.shards[0].words) : { unlocked: false, error: result.error };
  rec("a key shard of a different backup is refused with a sentence that says so", !unlockForeign.unlocked &&
    /different|another|other|does not belong|not part/i.test(result.error + unlockForeign.error), result.error + " | " + unlockForeign.error);

  forgetRecover();
  paste(backup.main[0]);
  paste(shard.payload);
  unlockFirst(shard.words);
  state = recoverState();
  rec("with 1 of 2 shards the app says how many more are needed", !state.ready && /1 of 2/.test(state.status.join(" ")), JSON.stringify(state.status));
  result = paste(shard.payload);
  rec("the same shard scanned twice is recognised", /already|again|twice|duplicate/i.test(result.message + result.error), result.message + result.error);

  forgetRecover();
  paste(shard.payload);
  unlockFirst(shard.words);
  paste(backup.shards[1].payload);
  unlockFirst(backup.shards[1].words);
  state = recoverState();
  rec("two shards but no main document: the app says the main document is missing", !state.ready &&
    /main document/i.test(state.status.join(" ")), JSON.stringify(state.status));

  // A long secret needs several main document codes; one is missing.
  const long = knownBackup("L".repeat(3000), 2, 3);
  forgetRecover();
  long.main.slice(1).forEach((part) => paste(part));
  state = recoverState();
  rec("main document with one code not scanned: the app says which part is missing", /1|missing|of 4|of \d/.test(state.status[0] || ""),
    "main codes: " + long.main.length + "; status: " + JSON.stringify(state.status));
  forgetRecover();
}

/**
 * Scanning the wrong thing in the wrong place.
 * @returns {Promise<void>}
 */
async function wrongPlace() {
  const backup = knownBackup("wrong place secret", 2, 3);
  const shard = backup.shards[0];
  const handoff = "TENON1 S " + shard.payload + " " + shard.words;
  const contribution = "TENON1 E " + wasm.generate_secret(new Uint8Array([1, 2, 3]));

  tab("receive");
  await photo("receive-scanner", await qrPicture(shard.payload), 2500);
  rec("Receive, shown a printed key shard code instead of a hand-off code: says what to do", $("receive-error").textContent.length > 20, $("receive-error").textContent);
  await photo("receive-scanner", await qrPicture(contribution), 2500);
  rec("Receive, shown a randomness contribution: says so", /contribution|random|not a hand-off|Make a new/i.test($("receive-error").textContent), $("receive-error").textContent);
  await photo("receive-scanner", await qrPicture("https://example.com"), 2500);
  rec("Receive, shown an unrelated QR code: says so", $("receive-error").textContent.length > 10, $("receive-error").textContent);

  tab("recover");
  forgetRecover();
  await photo("recover-scanner", await qrPicture(handoff), 2500);
  let state = recoverState();
  rec("Recover, shown a hand-off code: accepted or explained", state.locked === 1 || /unlocked: 1/.test(state.status.join(" ")) || state.error.length > 10,
    state.error || JSON.stringify(state.status));
  forgetRecover();
  await photo("recover-scanner", await qrPicture(contribution), 2500);
  state = recoverState();
  rec("Recover, shown a randomness contribution: explained", state.error.length > 10, state.error);
  await photo("recover-scanner", await qrPicture(wasm.version_line ? "TENON1 V 0.1.0 paperback-v0" : "x"), 2500);
  state = recoverState();
  rec("Recover, shown the page's version code: explained (not treated as a failure of the page)", /version/i.test(state.error + state.message), state.error + state.message);
  const none = await photo("recover-scanner", await qrPicture("x", { size: 4 }), 2500);
  rec("a photo with no readable code says so", none.length > 10, none);
  forgetRecover();

  tab("split");
  $("generate-box").open = true;
  await photo("entropy-scanner", await qrPicture(handoff), 2500);
  rec("Make-a-secret, shown a key shard hand-off code: refused with a sentence", $("entropy-error").textContent.length > 10, $("entropy-error").textContent);
  $("generate-box").open = false;
}

/**
 * Damaged or poor pictures of codes. A dense key shard code and a small
 * version code, each with several kinds of damage.
 * @returns {Promise<void>}
 */
async function poorPictures() {
  const backup = knownBackup("picture test", 2, 3);
  const dense = backup.shards[0].payload;
  tab("recover");
  const kinds = {
    "clean": {},
    "small (300 px)": { size: 300 },
    "tiny (180 px)": { size: 180 },
    "slightly blurred": { blur: 1.5 },
    "blurred": { blur: 3 },
    "tilted 7 degrees": { rotate: 7 },
    "tilted 30 degrees": { rotate: 30 },
    "sideways": { rotate: 90 },
    "upside down": { rotate: 180 },
    "low contrast": { contrast: 0.45 },
    "grainy": { noise: 60 },
    "strong JPEG compression": { jpeg: 0.2 },
    "edge cut off": { crop: 0.2 },
    "a third cut off": { crop: 0.45 },
    "taken at a slight angle": { keystone: 0.15 },
    "taken at a steep angle": { keystone: 0.4 },
    "glare spot": { glare: 0.9 },
    "half in shadow": { shadow: 0.45 },
    "grainy, tilted and compressed together": { noise: 40, rotate: 12, jpeg: 0.4 },
  };
  for (const [label, how] of Object.entries(kinds)) {
    forgetRecover();
    const note = await photo("recover-scanner", await qrPicture(dense, how), 2500);
    const read = recoverState().locked === 1;
    // Mild damage must be read. Heavy damage may defeat any reader; then the
    // app must say clearly that nothing was read and what to do, never stay
    // silent or read something wrong.
    const mustRead = ["clean", "small (300 px)", "slightly blurred", "tilted 7 degrees", "tilted 30 degrees", "sideways",
      "upside down", "low contrast", "grainy", "strong JPEG compression", "taken at a slight angle", "half in shadow"].includes(label);
    rec("dense key shard code, " + label + ": " + (mustRead ? "read" : "read, or the app says clearly that it could not"),
      read || (!mustRead && /No QR code could be read/.test(note)), read ? "read" : "NOT read. App said: " + note);
  }
  forgetRecover();
}

/**
 * No camera, or camera refused.
 * @returns {Promise<void>}
 */
async function noCamera() {
  const real = navigator.mediaDevices;
  const cases = {
    "permission refused": () => Promise.reject(new DOMException("denied", "NotAllowedError")),
    "no camera present": () => Promise.reject(new DOMException("none", "NotFoundError")),
    "camera busy in another app": () => Promise.reject(new DOMException("busy", "NotReadableError")),
  };
  tab("recover");
  const start = document.querySelector("#recover-scanner button");
  for (const [label, fake] of Object.entries(cases)) {
    Object.defineProperty(navigator, "mediaDevices", { value: { getUserMedia: fake }, configurable: true });
    start.click();
    await sleep(400);
    const note = document.querySelector("#recover-scanner p.hint").textContent;
    rec("camera problem (" + label + ") is explained in plain words with what to do next",
      /photo|paste/i.test(note) && !/NotAllowedError|NotFoundError|NotReadableError/.test(note), note);
  }
  Object.defineProperty(navigator, "mediaDevices", { value: undefined, configurable: true });
  start.click();
  await sleep(300);
  rec("browser without camera access is explained", /photo/i.test(document.querySelector("#recover-scanner p.hint").textContent),
    document.querySelector("#recover-scanner p.hint").textContent);
  tab("split");
  $("generate-box").open = true;
  $("entropy-camera").click();
  await sleep(300);
  rec("camera noise without a camera gives a sentence, and the other sources still work", $("entropy-error").textContent.length > 10, $("entropy-error").textContent);
  type($("entropy-text"), "still works without camera");
  $("generate-button").click();
  rec("a secret can still be made without any camera", $("secret-input").value.length === 43, $("secret-input").value.length + " characters");
  $("generate-box").open = false;

  // Whole recovery with no camera at all: paste only.
  const backup = knownBackup("no camera recovery", 2, 3);
  tab("recover");
  forgetRecover();
  paste(backup.main[0]);
  paste(backup.shards[0].payload);
  unlockFirst(backup.shards[0].words);
  paste(backup.shards[2].payload);
  unlockFirst(backup.shards[2].words);
  $("recover-button").click();
  await sleep(200);
  rec("full recovery by typing only, no camera", $("recover-output").value === "no camera recovery", $("recover-error").textContent);
  forgetRecover();
  Object.defineProperty(navigator, "mediaDevices", { value: real, configurable: true });
}

/**
 * Misclicks and accidents on the Split screen and around it.
 * @returns {Promise<void>}
 */
async function misclicks() {
  // Tapping "Split" again after shards were handed out.
  let first = await doSplit("misclick secret", 3, 2);
  const idBefore = first.id;
  $("split-button").click();
  await sleep(1500);
  const idAfter = $("result-id").textContent;
  rec("tapping Split a second time does not silently replace shards already handed out",
    idAfter === idBefore || !$("split-result").hidden && /forget|already|first/i.test($("split-error").textContent),
    idAfter === idBefore ? "kept " + idBefore + ". " + $("split-error").textContent : "REPLACED " + idBefore + " with " + idAfter + " without warning");

  // Editing the secret after the split.
  const input = $("secret-input");
  const editable = !input.readOnly && !input.disabled;
  rec("after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret)",
    !editable, editable ? "the box is still editable; the documents below silently keep the old secret" : "locked");

  // Leaving the page with documents not yet saved.
  const leave = new Event("beforeunload", { cancelable: true });
  window.dispatchEvent(leave);
  rec("closing or reloading the page with unsaved documents asks first", leave.defaultPrevented,
    leave.defaultPrevented ? "the browser will ask before leaving" : "NO warning: a reload loses every document");

  // One tap on the red button.
  $("forget-split").click();
  await sleep(200);
  const stillThere = !$("split-result").hidden;
  rec("one accidental tap on 'Finish and forget everything' does not wipe unsaved documents", stillThere,
    stillThere ? "asks for a second tap: " + $("forget-split").textContent : "everything was wiped by a single tap, nothing had been saved");
  if (stillThere) {
    $("forget-split").click();
    await sleep(200);
    rec("the second tap does forget everything", $("split-result").hidden && $("secret-input").value === "", "");
  }

  // The app shows which documents were already saved or handed off.
  first = await doSplit("tracking secret", 3, 2);
  const save = [...document.querySelectorAll("#result-list button")].find((b) => b.textContent.startsWith("Save PDF"));
  const before = $("result-list").textContent;
  save.click();
  await sleep(300);
  const after = $("result-list").textContent;
  rec("the list shows which documents have been saved or handed off", before !== after,
    before !== after ? "marked after saving" : "no mark: with 5 shards it is easy to lose track of who has theirs");
  forgetSplit();

  // "Make secret" over a secret someone already typed.
  tab("split");
  type($("secret-input"), "typed by hand, important");
  $("generate-box").open = true;
  type($("entropy-text"), "abc");
  $("generate-button").click();
  await sleep(200);
  const overwritten = $("secret-input").value !== "typed by hand, important";
  rec("'Make secret' does not silently overwrite a secret already typed", !overwritten,
    overwritten ? "the typed secret was replaced without asking" : "kept; " + $("entropy-error").textContent);
  if (!overwritten) {
    $("generate-button").click();
    await sleep(200);
  }
  $("generate-box").open = false;
  type($("secret-input"), "");

  // Recover: leaving mid-way, and the red button.
  const backup = knownBackup("recover misclick", 2, 3);
  tab("recover");
  forgetRecover();
  paste(backup.main[0]);
  paste(backup.shards[0].payload);
  unlockFirst(backup.shards[0].words);
  const leave2 = new Event("beforeunload", { cancelable: true });
  window.dispatchEvent(leave2);
  rec("reloading in the middle of a recovery asks first", leave2.defaultPrevented, leave2.defaultPrevented ? "asks" : "NO warning: scanned pages and typed codewords are lost");
  tab("how");
  tab("recover");
  rec("looking at another tab and coming back keeps the recovery", /1 of 2/.test(recoverState().status.join(" ")), JSON.stringify(recoverState().status));
  $("forget-recover").click();
  await sleep(200);
  const kept = /1 of 2/.test(recoverState().status.join(" "));
  rec("one accidental tap on 'Forget everything' in Recover does not wipe the progress", kept, kept ? "asks for a second tap" : "wiped by a single tap");
  forgetRecover();

  // Half-typed codewords must survive another page being scanned.
  paste(backup.main[0]);
  paste(backup.shards[0].payload);
  type(document.querySelector("#recover-locked textarea"), "half typed words");
  paste(backup.shards[1].payload);
  const boxes = [...document.querySelectorAll("#recover-locked textarea")].map((box) => box.value);
  rec("codewords typed halfway are kept when another page is scanned", boxes.includes("half typed words"), JSON.stringify(boxes));
  const remove = [...document.querySelectorAll("#recover-locked button")].find((b) => /remove/i.test(b.textContent));
  if (remove) remove.click();
  rec("a key shard scanned by mistake can be taken out again", !!remove && recoverState().locked === 1, remove ? "locked now: " + recoverState().locked : "no button for it");
  forgetRecover();

  // Saving enough key shards on the one device that split defeats the split.
  await doSplit("one device secret", 3, 2);
  const saves = [...document.querySelectorAll("#result-list li[data-shard] button, #result-list li button")]
    .filter((b) => b.textContent.startsWith("Save PDF"));
  saves[1].click();
  saves[2].click();
  await sleep(200);
  const warning = $("split-device-warning");
  rec("saving 2 of 2-needed key shards on one device brings a warning", !!warning && !warning.hidden, warning && !warning.hidden ? warning.textContent : "no warning: the device that split now holds enough files to open the secret");
  forgetSplit();

  // With nothing in memory there must be no nagging.
  const leave3 = new Event("beforeunload", { cancelable: true });
  window.dispatchEvent(leave3);
  rec("with nothing in memory, leaving the page is not blocked", !leave3.defaultPrevented, "");
}

/**
 * A real reload in the middle of a split. The driver remembers which phase
 * it is in on the server, because the page (correctly) remembers nothing.
 * @returns {Promise<boolean>} True if the page is about to reload (stop the run).
 */
async function reloadAccident() {
  const phase = await fetch("/_sim/get/" + RUN + "/reload-" + DEV);
  if (!phase.ok) {
    await doSplit("reload secret", 3, 2);
    await put("reload-" + DEV, results.length ? JSON.stringify(results) : "[]");
    // The page may ask "leave?" through beforeunload; a script reload skips the question in
    // automated browsers, which is what we want here: see what is left afterwards.
    window.onbeforeunload = null;
    window.addEventListener("beforeunload", (event) => event.stopImmediatePropagation(), true);
    location.reload();
    return true;
  }
  const earlier = JSON.parse(await phase.text());
  results.push(...earlier);
  tab("split");
  rec("after an accidental reload nothing secret is left on the page (by design)", $("secret-input").value === "" && $("split-result").hidden,
    "secret box: " + ($("secret-input").value ? "STILL FILLED" : "empty") + "; documents: " + ($("split-result").hidden ? "gone" : "STILL SHOWN"));
  rec("after a reload nothing was written to the device's storage", localStorage.length === 0 && sessionStorage.length === 0 && document.cookie === "",
    "localStorage " + localStorage.length + ", sessionStorage " + sessionStorage.length + ", cookies '" + document.cookie + "'");
  return false;
}

/**
 * Live camera path, for browsers started with a pretend camera that plays a
 * film of a printed page (Chrome) or a test pattern (Firefox).
 * @returns {Promise<void>}
 */
async function liveCamera() {
  tab("recover");
  document.querySelector("#recover-scanner button").click();
  const video = await waitFor(() => {
    const element = document.querySelector("#recover-scanner video");
    return element && !element.hidden && element.videoWidth ? element : null;
  }, 10000);
  rec("the live camera opens and shows a picture", !!video, video ? video.videoWidth + "x" + video.videoHeight : document.querySelector("#recover-scanner p.hint").textContent);
  if (PARAMS.get("expect") === "main") {
    const done = await waitFor(() => /complete/.test(recoverState().status.join(" ")), 25000);
    rec("the live camera reads the main document from a filmed page", !!done, JSON.stringify(recoverState().status));
  }
  if (PARAMS.get("expect") === "shard") {
    const done = await waitFor(() => recoverState().locked === 1, 25000);
    rec("the live camera reads the dense key shard code from a filmed page", !!done, JSON.stringify(recoverState()));
  }
  document.querySelector("#recover-scanner button").click();
  forgetRecover();
  tab("split");
  $("generate-box").open = true;
  $("entropy-camera").click();
  const added = await waitFor(() => /Camera noise/.test($("entropy-list").textContent) || $("entropy-error").textContent, 15000);
  rec("camera noise is added to the randomness pool", /Camera noise/.test($("entropy-list").textContent), $("entropy-error").textContent || "added");
}

/** Which functions each value of "sim" runs. */
const SIMS = {
  dealer: [dealer],
  holder: [holder],
  recoverer: [recoverer],
  failures: [groupSizes, manualEntry, wrongPlace, noCamera, misclicks],
  pictures: [poorPictures],
  reload: [reloadAccident],
  camera: [liveCamera],
};

/**
 * Runs the chosen simulation and reports.
 * @returns {Promise<void>}
 */
async function run() {
  const errors = [];
  window.addEventListener("error", (event) => errors.push(String(event.message)));
  window.addEventListener("unhandledrejection", (event) => errors.push("promise: " + String(event.reason)));
  let stop = false;
  try {
    wasm = await import("/pkg/tenon_web.js");
    await waitFor(() => $("version").textContent, 20000);
    rec("the app loads", !!$("version").textContent && !$("load-error").textContent, $("load-error").textContent || "version " + $("version").textContent);
    catchSaves();
    for (const step of SIMS[SIM] || []) {
      try {
        stop = (await step()) === true;
        if (stop) return;
      } catch (error) {
        rec(step.name + " ran to the end", false, "driver or app error: " + (error && error.stack ? error.stack.slice(0, 300) : error));
      }
    }
  } catch (error) {
    rec("the app loads", false, String(error));
  }
  rec("no script errors on the page", errors.length === 0, errors.join(" | "));
  // The run is over: do not let the app's "leave the page?" question hold up closing the browser.
  window.addEventListener("beforeunload", (event) => event.stopImmediatePropagation(), true);
  await fetch("/_sim/report/" + RUN, {
    method: "POST",
    body: JSON.stringify({ run: RUN, sim: SIM, dev: DEV, agent: navigator.userAgent, results }),
  });
}

run();
