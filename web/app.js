/**
 * app.js: what the buttons of the tenon web app do.
 *
 * Project: tenon (fork of paperback).
 *
 * This file has no cryptography in it. It collects input from the page, calls
 * the Rust code (compiled to WebAssembly, loaded from ./pkg/tenon_web.js), and
 * shows the results. The Rust functions it calls are documented in
 * pkg/tenon-web/src/bindings.rs.
 *
 * Rules this file follows on purpose:
 *   - Nothing is stored: no localStorage, no cookies, no IndexedDB. Secrets and
 *     PDFs live in page memory and are gone when the tab closes.
 *   - Nothing is sent: there is no fetch() or other network call here. The page's
 *     Content Security Policy (see index.html) would block one anyway.
 *
 * @author Claude (Anthropic), written for and prompted by William Munnich
 * @date Last edited 2026-12-21
 */

import init, {
  BackupSet,
  ReceiveSession,
  RecoverySession,
  generate_secret,
  limits,
  qr_svg,
  recovery_sheet,
  scan_rgba,
  self_test,
  version,
} from "./pkg/tenon_web.js";

/** Longest side, in pixels, of a camera frame handed to the QR reader. Bigger is slower; smaller cannot resolve the dense main document codes. */
const SCAN_MAX_SIDE = 1400;

/** Milliseconds between two attempts to read a QR code from the camera. */
const SCAN_INTERVAL_MS = 200;

/** Scribble points asked for before "Make secret" stops warning. A soft target, not a security limit: system randomness is always mixed in. */
const SCRIBBLE_TARGET_POINTS = 300;

/**
 * Finds a page element by its id.
 * @param {string} id - The element's id attribute.
 * @returns {HTMLElement} The element.
 */
function $(id) {
  return document.getElementById(id);
}

/**
 * Shows or hides an error line.
 * @param {HTMLElement} element - The error paragraph.
 * @param {string} [message] - Text to show; leave out to hide the line.
 * @returns {void}
 */
function showError(element, message) {
  element.textContent = message || "";
  element.hidden = !message;
}

/**
 * Creates an element with text, to avoid building HTML from strings.
 * @param {string} tag - Tag name, like "li" or "button".
 * @param {string} [text] - Text content.
 * @param {string} [className] - CSS class.
 * @returns {HTMLElement} The new element.
 */
function make(tag, text, className) {
  const element = document.createElement(tag);
  if (text) element.textContent = text;
  if (className) element.className = className;
  if (tag === "button") element.type = "button";
  return element;
}

/**
 * Offers bytes to the user as a file download.
 * The temporary link is removed straight away so the app keeps no reference.
 * @param {Uint8Array} bytes - File contents.
 * @param {string} fileName - Suggested file name.
 * @param {string} mimeType - For example "application/pdf".
 * @returns {void}
 */
function saveFile(bytes, fileName, mimeType) {
  const url = URL.createObjectURL(new Blob([bytes], { type: mimeType }));
  const link = document.createElement("a");
  link.href = url;
  link.download = fileName;
  document.body.append(link);
  link.click();
  link.remove();
  // Give the browser a moment to start the download before dropping the data.
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}

/**
 * Opens the system share sheet (AirDrop, Quick Share, print, ...) for a PDF.
 * Falls back to a normal download where sharing files is not supported.
 * @param {Uint8Array} bytes - The PDF.
 * @param {string} fileName - File name.
 * @returns {Promise<void>}
 */
async function sharePdf(bytes, fileName) {
  const file = new File([bytes], fileName, { type: "application/pdf" });
  if (navigator.canShare && navigator.canShare({ files: [file] })) {
    try {
      await navigator.share({ files: [file], title: fileName });
    } catch (error) {
      // AbortError only means the user closed the share sheet.
      if (error.name !== "AbortError") saveFile(bytes, fileName, "application/pdf");
    }
  } else {
    saveFile(bytes, fileName, "application/pdf");
  }
}

/**
 * Adds "Save PDF" and "Share" buttons for one PDF to a list item.
 * @param {HTMLElement} item - The list item to add buttons to.
 * @param {function(): Uint8Array} getBytes - Returns the PDF when a button is tapped.
 * @param {string} fileName - File name for the PDF.
 * @returns {void}
 */
function addPdfButtons(item, getBytes, fileName) {
  const save = make("button", "Save PDF", "secondary");
  save.addEventListener("click", () => saveFile(getBytes(), fileName, "application/pdf"));
  const share = make("button", "Share", "secondary");
  share.addEventListener("click", () => sharePdf(getBytes(), fileName));
  item.append(save, share);
}

/* ------------------------------------------------------------------ */
/* Scanner: camera preview plus photo fallback                         */
/* ------------------------------------------------------------------ */

/**
 * Reads QR codes from a picture source by drawing it on a canvas.
 * @param {CanvasImageSource} source - A video element or an image.
 * @param {number} width - Source width in pixels.
 * @param {number} height - Source height in pixels.
 * @param {HTMLCanvasElement} canvas - A scratch canvas, reused between calls.
 * @returns {string[]} The texts of the QR codes found.
 */
function readCodes(source, width, height, canvas) {
  if (!width || !height) return [];
  const scale = Math.min(1, SCAN_MAX_SIDE / Math.max(width, height));
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  const context = canvas.getContext("2d", { willReadFrequently: true });
  context.drawImage(source, 0, 0, canvas.width, canvas.height);
  const pixels = context.getImageData(0, 0, canvas.width, canvas.height);
  return JSON.parse(scan_rgba(pixels.data, canvas.width, canvas.height));
}

/**
 * Builds a scanner inside a container: a "Start camera" button with a live
 * preview, and a "Use a photo" button that works even where live camera
 * access is not allowed.
 * @param {HTMLElement} container - Where to put the scanner.
 * @param {function(string): void} onText - Called once for each QR text read.
 * @returns {{stop: function(): void}} Call stop() to switch the camera off.
 */
function createScanner(container, onText) {
  const canvas = document.createElement("canvas");
  const video = document.createElement("video");
  video.playsInline = true; // iPhone: stay in the page instead of going full screen
  video.muted = true;
  video.hidden = true;

  const startButton = make("button", "Start camera");
  const photoButton = make("button", "Use a photo", "secondary");
  const photoInput = document.createElement("input");
  photoInput.type = "file";
  photoInput.accept = "image/*";
  photoInput.capture = "environment";
  photoInput.hidden = true;
  const note = make("p", "", "hint");
  container.append(startButton, photoButton, photoInput, video, note);

  let stream = null;
  let timer = null;
  // The same code stays in view for many frames; report each text only once
  // until a different one is seen.
  let lastText = "";

  /**
   * Switches the camera off and hides the preview.
   * @returns {void}
   */
  function stop() {
    if (timer) clearInterval(timer);
    timer = null;
    if (stream) stream.getTracks().forEach((track) => track.stop());
    stream = null;
    video.srcObject = null;
    video.hidden = true;
    startButton.textContent = "Start camera";
  }

  /**
   * Switches the camera on and starts looking for QR codes.
   * @returns {Promise<void>}
   */
  async function start() {
    note.textContent = "";
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      note.textContent = "Live camera is not available here. Use a photo instead.";
      return;
    }
    try {
      stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: "environment", width: { ideal: 1920 }, height: { ideal: 1080 } },
        audio: false,
      });
    } catch (error) {
      note.textContent = "The camera could not be opened (" + error.name + "). Use a photo instead.";
      return;
    }
    video.srcObject = stream;
    video.hidden = false;
    await video.play();
    startButton.textContent = "Stop camera";
    timer = setInterval(() => {
      for (const text of readCodes(video, video.videoWidth, video.videoHeight, canvas)) {
        if (text !== lastText) {
          lastText = text;
          onText(text);
        }
      }
    }, SCAN_INTERVAL_MS);
  }

  startButton.addEventListener("click", () => (stream ? stop() : start()));
  photoButton.addEventListener("click", () => photoInput.click());
  photoInput.addEventListener("change", async () => {
    const file = photoInput.files[0];
    photoInput.value = "";
    if (!file) return;
    const bitmap = await createImageBitmap(file);
    const texts = readCodes(bitmap, bitmap.width, bitmap.height, canvas);
    bitmap.close();
    note.textContent = texts.length ? "" : "No QR code found in that photo. Move closer and try again.";
    texts.forEach(onText);
  });

  return { stop };
}

/* ------------------------------------------------------------------ */
/* Tabs                                                                */
/* ------------------------------------------------------------------ */

/** Scanners that must be switched off when the user leaves their tab. */
const scanners = [];

/**
 * Shows one section and hides the others.
 * @param {string} name - "split", "receive", "recover", "how" or "check".
 * @returns {void}
 */
function showTab(name) {
  scanners.forEach((scanner) => scanner.stop());
  for (const button of $("tabs").querySelectorAll("button")) {
    const isActive = button.dataset.tab === name;
    button.classList.toggle("active", isActive);
    $("tab-" + button.dataset.tab).hidden = !isActive;
  }
}

/* ------------------------------------------------------------------ */
/* Hand-off overlay: a full-screen QR code                              */
/* ------------------------------------------------------------------ */

/**
 * Shows hand-off codes full screen, one at a time.
 * @param {string} title - What is being handed off, shown above the code.
 * @param {string[]} codes - The texts to show as QR codes, in order.
 * @returns {void}
 */
function showOverlay(title, codes) {
  let index = 0;

  /**
   * Draws the current code.
   * @returns {void}
   */
  function draw() {
    // qr_svg returns SVG markup made by our own Rust code from our own data,
    // so placing it in the page as markup is safe.
    $("overlay-qr").innerHTML = qr_svg(codes[index]);
    $("overlay-step").textContent = codes.length > 1 ? "Code " + (index + 1) + " of " + codes.length : "";
    $("overlay-next").hidden = codes.length < 2;
  }

  $("overlay-title").textContent = title;
  $("overlay-next").onclick = () => {
    index = (index + 1) % codes.length;
    draw();
  };
  $("overlay-close").onclick = () => {
    $("overlay-qr").innerHTML = "";
    $("overlay").hidden = true;
  };
  draw();
  $("overlay").hidden = false;
}

/* ------------------------------------------------------------------ */
/* Split                                                               */
/* ------------------------------------------------------------------ */

/** The current split, or null. Holds the PDFs in memory until "forget". */
let backupSet = null;

/**
 * The current break-glass copies. Each is a separate set (own keys, one main
 * document, one key shard) that its one holder can open alone.
 * @type {BackupSet[]}
 */
let breakGlassSets = [];

/** Raw numbers from scribbles: x, y and time of every point. */
let scribblePoints = [];

/**
 * Updates the "n of max bytes" line under the secret box.
 * @param {number} maxBytes - The size limit.
 * @returns {void}
 */
function updateSecretSize(maxBytes) {
  const bytes = new TextEncoder().encode($("secret-input").value).length;
  $("secret-size").textContent = bytes + " of " + maxBytes + " bytes";
}

/**
 * Wires up the scribble box: records every point drawn and shows the trail.
 * @returns {void}
 */
function setupScribblePad() {
  const pad = $("scribble-pad");
  const context = pad.getContext("2d");
  let drawing = false;

  /**
   * Records one pointer position and draws a dot there.
   * @param {PointerEvent} event - The pointer event.
   * @returns {void}
   */
  function addPoint(event) {
    const box = pad.getBoundingClientRect();
    const x = ((event.clientX - box.left) / box.width) * pad.width;
    const y = ((event.clientY - box.top) / box.height) * pad.height;
    // The timing between points is unpredictable to the microsecond, so it is
    // recorded too; it adds more randomness than the shape of the scribble.
    scribblePoints.push(x, y, performance.now(), event.pressure || 0);
    context.fillStyle = getComputedStyle(document.body).color;
    context.fillRect(x - 1.5, y - 1.5, 3, 3);
    $("scribble-count").textContent = scribblePoints.length / 4 + " points collected.";
  }

  pad.addEventListener("pointerdown", (event) => {
    drawing = true;
    pad.setPointerCapture(event.pointerId);
    addPoint(event);
  });
  pad.addEventListener("pointermove", (event) => {
    if (drawing) addPoint(event);
  });
  pad.addEventListener("pointerup", () => (drawing = false));
  pad.addEventListener("pointercancel", () => (drawing = false));

  $("scribble-clear").addEventListener("click", clearScribbles);
}

/**
 * Forgets the scribbles and wipes the box.
 * @returns {void}
 */
function clearScribbles() {
  const pad = $("scribble-pad");
  scribblePoints = [];
  pad.getContext("2d").clearRect(0, 0, pad.width, pad.height);
  $("scribble-count").textContent = "0 points collected.";
}

/**
 * Makes a new secret from the scribbles plus system randomness and puts it in
 * the secret box.
 * @param {number} maxBytes - The size limit, for the size line.
 * @returns {void}
 */
function generateSecret(maxBytes) {
  const points = scribblePoints.length / 4;
  if (points < SCRIBBLE_TARGET_POINTS) {
    $("scribble-count").textContent =
      points + " points collected. Keep scribbling until there are at least " + SCRIBBLE_TARGET_POINTS + ".";
    return;
  }
  // Float64Array keeps every digit of the positions and timings.
  const bytes = new Uint8Array(new Float64Array(scribblePoints).buffer);
  $("secret-input").value = generate_secret(bytes);
  updateSecretSize(maxBytes);
  clearScribbles();
}

/**
 * Lists one set of documents (a main document and its key shards) with
 * Save, Share and Hand-off buttons for each.
 * @param {HTMLElement} list - The list element to fill.
 * @param {BackupSet} set - The set to list.
 * @param {string} filePrefix - Put in front of every file name ("" or "BREAK-GLASS-").
 * @param {string} mainNote - One line under "Main document" saying what it is.
 * @returns {void}
 */
function renderSet(list, set, filePrefix, mainNote) {
  const summary = JSON.parse(set.summary());
  list.replaceChildren();

  const mainItem = make("li");
  mainItem.append(make("strong", "Main document"), make("div", mainNote, "hint"));
  addPdfButtons(mainItem, () => set.main_pdf(), filePrefix + "main_document-" + summary.document_id + ".pdf");
  const mainHandoff = make("button", "Hand off by QR", "secondary");
  mainHandoff.addEventListener("click", () =>
    showOverlay("Main document " + summary.document_id, JSON.parse(set.main_handoff())));
  mainItem.append(mainHandoff);
  list.append(mainItem);

  summary.shards.forEach((shard, index) => {
    const item = make("li");
    const title = summary.shards.length === 1 ? "Key shard" : "Key shard " + (index + 1);
    item.append(make("strong", title + " (" + shard.id + ")"));
    addPdfButtons(item, () => set.shard_pdf(index),
      filePrefix + "key_shard-" + summary.document_id + "-" + shard.id + ".pdf");
    const handoff = make("button", "Hand off by QR", "secondary");
    handoff.addEventListener("click", () =>
      showOverlay(title + ": show only to its holder", [set.shard_handoff(index)]));
    item.append(handoff);
    list.append(item);
  });
}

/**
 * Splits the secret and lists the resulting documents with their buttons.
 * Also makes as many separate break-glass copies as were asked for.
 * @returns {void}
 */
function split() {
  showError($("split-error"));
  forgetSplit(false);
  const secret = new TextEncoder().encode($("secret-input").value);
  const shardCount = Number($("shard-count").value);
  const quorumSize = Number($("quorum-size").value);
  // Break-glass copies protect their own secret if one was typed, else the same secret.
  const glassCount = Number($("glass-count").value) || 0;
  const glassText = $("glass-secret").value;
  const glassSecret = glassText ? new TextEncoder().encode(glassText) : secret;
  try {
    if (glassCount < 0 || glassCount > 8) throw new Error("Make between 0 and 8 break-glass copies.");
    backupSet = new BackupSet(secret, quorumSize, shardCount, $("sealed").checked);
    for (let i = 0; i < glassCount; i++) breakGlassSets.push(BackupSet.break_glass(glassSecret));
  } catch (error) {
    forgetSplit(false);
    showError($("split-error"), error.message);
    return;
  }

  const summary = JSON.parse(backupSet.summary());
  $("result-id").textContent = summary.document_id;
  $("result-quorum").textContent = summary.quorum_size;
  $("result-total").textContent = summary.shards.length;
  renderSet($("result-list"), backupSet, "", "The encrypted secret. Useless without enough key shards.");

  $("glass-result").hidden = breakGlassSets.length === 0;
  $("glass-what").textContent = glassText ? "the separate break-glass secret" : "the whole secret";
  breakGlassSets.forEach((set, index) => {
    const id = JSON.parse(set.summary()).document_id;
    const heading = make("h4", "Copy " + (index + 1) + " ");
    heading.append(make("span", id, "mono"));
    const list = make("ul", "", "items");
    renderSet(list, set, "BREAK-GLASS-" + (index + 1) + "-",
      "With its one key shard, this opens the secret. Give both to this copy's holder only.");
    $("glass-sets").append(heading, list);
  });

  $("split-result").hidden = false;
  $("split-result").scrollIntoView({ behavior: "smooth" });
}

/**
 * Drops the current split (and break-glass set) from memory.
 * @param {boolean} clearSecret - Also empty the secret box.
 * @returns {void}
 */
function forgetSplit(clearSecret) {
  if (backupSet) backupSet.free();
  breakGlassSets.forEach((set) => set.free());
  backupSet = null;
  breakGlassSets = [];
  $("result-list").replaceChildren();
  $("glass-sets").replaceChildren();
  $("split-result").hidden = true;
  if (clearSecret) {
    $("glass-secret").value = "";
    $("secret-input").value = "";
    $("secret-input").dispatchEvent(new Event("input"));
    clearScribbles();
  }
}

/* ------------------------------------------------------------------ */
/* Receive                                                             */
/* ------------------------------------------------------------------ */

/** The hand-off being received. Replaced after each finished document. */
let receiveSession = null;

/**
 * Handles one QR text scanned on the Receive tab.
 * @param {string} text - The scanned text.
 * @returns {void}
 */
function onReceiveText(text) {
  showError($("receive-error"));
  let received;
  try {
    received = receiveSession.add_text(text);
  } catch (error) {
    showError($("receive-error"), error.message);
    return;
  }
  if (!received) {
    $("receive-status").textContent = receiveSession.remaining() + " more code(s) to scan. Ask for the next code.";
    return;
  }
  const bytes = received.pdf();
  const fileName = received.file_name();
  const label = received.kind() === "key_shard" ? "Key shard" : "Main document";
  received.free();
  receiveSession.free();
  receiveSession = new ReceiveSession();

  const item = make("li");
  item.append(make("strong", label + " received"), make("div", fileName, "hint"));
  addPdfButtons(item, () => bytes, fileName);
  $("receive-list").prepend(item);
  $("receive-status").textContent = "Done. Save or print the PDF, then close this page.";
}

/* ------------------------------------------------------------------ */
/* Recover                                                             */
/* ------------------------------------------------------------------ */

/** The recovery in progress. */
let recoverySession = null;

/** The recovered secret, kept only so "Save as file" can write the exact bytes. */
let recoveredBytes = null;

/**
 * Handles one code scanned or pasted on the Recover tab.
 * @param {string} text - The text of the code.
 * @returns {void}
 */
function onRecoverText(text) {
  showError($("recover-error"));
  let result;
  try {
    result = JSON.parse(recoverySession.add_text(text));
  } catch (error) {
    showError($("recover-error"), error.message);
    return;
  }
  const messages = {
    main_part: "Main document code stored. " + result.remaining + " more to scan.",
    main_complete: "Main document complete.",
    shard: "Key shard stored. Type its codewords below.",
    checksum: "That is a checksum code. It is not needed; scan the other codes.",
    duplicate: "Already scanned.",
  };
  $("recover-message").textContent = messages[result.kind] || "";
  renderRecovery();
}

/**
 * Redraws the progress list and the codeword boxes from the session's status.
 * @returns {void}
 */
function renderRecovery() {
  const status = JSON.parse(recoverySession.status());
  const list = $("recover-status");
  list.replaceChildren();

  let mainLine = "Main document: not scanned yet";
  if (status.document_id) mainLine = "Main document: complete (backup " + status.document_id + ")";
  else if (status.main_parts_remaining !== null) mainLine = "Main document: " + status.main_parts_remaining + " code(s) still to scan";
  list.append(make("li", mainLine));
  if (status.main_checksum) {
    const item = make("li", "Checksum, compare with the page: ");
    item.append(make("code", status.main_checksum));
    list.append(item);
  }
  const needed = status.quorum_size === null ? "?" : status.quorum_size;
  list.append(make("li", "Key shards unlocked: " + status.unlocked_shards.length + " of " + needed +
    (status.unlocked_shards.length ? " (" + status.unlocked_shards.join(", ") + ")" : "")));

  const locked = $("recover-locked");
  locked.replaceChildren();
  status.locked_shards.forEach((checksum) => {
    const box = make("details");
    box.open = true;
    box.append(make("summary", "Key shard waiting for codewords"));
    const line = make("p", "Checksum: ", "hint");
    line.append(make("code", checksum));
    const words = make("textarea");
    words.rows = 3;
    words.placeholder = "The 24 codewords from this shard's page, in order";
    words.autocapitalize = "off";
    words.spellcheck = false;
    const error = make("p", "", "error");
    error.hidden = true;
    const unlock = make("button", "Unlock");
    unlock.addEventListener("click", () => {
      try {
        recoverySession.unlock_shard(checksum, words.value);
        renderRecovery();
      } catch (problem) {
        showError(error, problem.message);
      }
    });
    box.append(line, words, unlock, error);
    locked.append(box);
  });

  $("recover-button").disabled = !status.ready;
}

/**
 * Rebuilds the secret and shows it.
 * @returns {void}
 */
function recover() {
  showError($("recover-error"));
  try {
    recoveredBytes = recoverySession.recover();
  } catch (error) {
    showError($("recover-error"), error.message);
    return;
  }
  let text;
  try {
    // fatal: true makes non-text secrets (like key files) throw instead of
    // being shown as garbage.
    text = new TextDecoder("utf-8", { fatal: true }).decode(recoveredBytes);
  } catch {
    text = "(This secret is not text: " + recoveredBytes.length + " bytes. Use Save as file.)";
  }
  $("recover-output").value = text;
  $("recover-result").hidden = false;
}

/**
 * Drops the recovery, the secret and the camera from memory.
 * @returns {void}
 */
function forgetRecovery() {
  if (recoverySession) recoverySession.free();
  recoverySession = new RecoverySession();
  recoveredBytes = null;
  $("recover-output").value = "";
  $("recover-result").hidden = true;
  $("recover-paste").value = "";
  $("recover-message").textContent = "";
  showError($("recover-error"));
  renderRecovery();
}

/* ------------------------------------------------------------------ */
/* Start-up                                                            */
/* ------------------------------------------------------------------ */

/**
 * Shows the "you are online" warning when the device has a network.
 * @returns {void}
 */
function updateOnlineWarning() {
  $("online-warning").hidden = !navigator.onLine;
}

/**
 * Loads the WebAssembly code and connects every button.
 * @returns {Promise<void>}
 */
async function main() {
  try {
    await init();
  } catch (error) {
    showError($("load-error"), "The app could not start: " + error.message);
    return;
  }
  const { max_secret_bytes: maxBytes, max_shards: maxShards } = JSON.parse(limits());
  $("version").textContent = version();
  $("shard-count").max = maxShards;
  $("quorum-size").max = maxShards;

  for (const button of $("tabs").querySelectorAll("button")) {
    button.addEventListener("click", () => showTab(button.dataset.tab));
  }

  // Split
  $("secret-input").addEventListener("input", () => updateSecretSize(maxBytes));
  updateSecretSize(maxBytes);
  setupScribblePad();
  $("generate-button").addEventListener("click", () => generateSecret(maxBytes));
  $("split-button").addEventListener("click", split);
  $("forget-split").addEventListener("click", () => forgetSplit(true));

  // Receive
  receiveSession = new ReceiveSession();
  scanners.push(createScanner($("receive-scanner"), onReceiveText));

  // Recover
  recoverySession = new RecoverySession();
  scanners.push(createScanner($("recover-scanner"), onRecoverText));
  $("recover-paste-button").addEventListener("click", () => {
    onRecoverText($("recover-paste").value);
    $("recover-paste").value = "";
  });
  $("recover-button").addEventListener("click", recover);
  $("recover-copy").addEventListener("click", () => navigator.clipboard.writeText($("recover-output").value));
  $("recover-save").addEventListener("click", () => saveFile(recoveredBytes, "recovered-secret.bin", "application/octet-stream"));
  $("forget-recover").addEventListener("click", forgetRecovery);
  renderRecovery();

  // How it works: show the exact text that is printed on every PDF.
  const sheet = recovery_sheet();
  $("sheet-text").textContent = sheet;
  $("sheet-save").addEventListener("click", () =>
    saveFile(new TextEncoder().encode(sheet), "tenon-recovery-steps.txt", "text/plain"));

  // Check
  $("selftest-button").addEventListener("click", () => {
    $("selftest-result").textContent = "Running...";
    // A short delay lets the browser paint "Running..." before the work starts.
    setTimeout(() => {
      try {
        $("selftest-result").textContent = self_test();
      } catch (error) {
        $("selftest-result").textContent = "FAILED: " + error.message;
      }
    }, 30);
  });

  updateOnlineWarning();
  window.addEventListener("online", updateOnlineWarning);
  window.addEventListener("offline", updateOnlineWarning);

  // The service worker keeps a copy of the app's files so it opens offline.
  // It only works over https or on localhost; elsewhere this is skipped.
  if ("serviceWorker" in navigator) {
    navigator.serviceWorker.register("sw.js").catch(() => {});
  }
}

main();
