# Decisions

Bigger choices, with the date, the reason, and what was rejected. Newest first.

## 2026-12-21 · Simulations drive the real app in three browsers; the app guards against the mistakes they found

- Decided: `./build.sh simulate` opens the built app in the installed Chrome, Firefox and Safari and operates it by an injected script (`tools/simulate/`). A small local server stands in for "the air" between devices and turns PDFs into page pictures. Findings and limits: `docs/simulations/README.md`.
- Decided, from the findings: lock the Split form while documents are in memory; two taps to forget; ask before leaving the page; ticks on handed-out documents; plain-words summary of the numbers; codeword checking with the BIP-39 word list (position of a wrong word, close words, count, order); every scanner names a code of the wrong kind; Recover accepts hand-off codes and text with spaces; break-glass hand-off codes are marked (`GS`, `GM`) so the receiving device prints the break-glass notice; a warning when one device has saved enough key shards to open the secret; the photo picker no longer forces the camera.
- Why: the first run found no failure in the cryptography or between browsers, but 24 ways a person could lose a backup or be left without a useful message.
- Rejected: storing the split or the recovery in the browser so a reload loses nothing. It would put secrets on disk; the page asks before leaving instead.
- Rejected: a confirmation dialog for "forget". Dialog boxes are easy to tap through and differ between phones; a second tap on the same button with a count of unsaved documents says more.
- Rejected: installing a browser-automation package (Playwright). The installed browsers are enough, and nothing has to be downloaded.
- Not changed: hand-off codes of the kinds `S` and `M` made by earlier copies still work.

## 2026-12-21 · Every page carries its version, and the app can check it

- **Decided:** the recovery sheet of every PDF starts with "MADE WITH tenon X (paper format: F)" and a QR code holding `TENON1 V X F`. The Check tab has a scanner that answers "You are in the correct version" or "You are in the incorrect version ... use tenon X, tag vX". Releases are tagged `vX` in git so that the named version can be fetched.
- **Why:** William asked for an easy-to-understand check for the "format may change" warning, with a separate scan area.
- **Rule:** a page fits if its format name equals this build's (`FORMAT_NAME`), whatever the tenon version. Any other tenon or paperback code that this build can take apart also counts as "correct", with a hint to scan the version code for the exact answer.
- **To remember:** when the paper format really changes, change `FORMAT_NAME` and the crate version together, and tag the last commit of the old format.

## 2026-12-21 · One randomness pool with several sources; no Bluetooth

- **Decided:** the "make a secret together" box mixes scribbles, typed text, camera noise and contributions from other phones (scanned as QR codes) into one hash with the device's own random numbers. Any mix, any order.
- **Why:** William asked for an "entropy engine" combining screen scribbles, camera and Bluetooth, usable together or one after another, on iPhone, Android and laptops in any mix.
- **Bluetooth rejected, again:** web pages cannot connect two phones over Bluetooth (none on iPhone; elsewhere only to accessories). Checked 2026-12-21 against caniuse.com/web-bluetooth (no support in Safari on iOS through 26.5; Chrome on Android and desktop yes; Firefox no), the WebKit bug tracker (no plans), and Chrome's developer documentation (a page acts in the central role only, connecting to a remote GATT server; nothing lets a page advertise or be connected to). Two phones' browsers therefore cannot connect to each other even where the API exists, because neither can be the peripheral. Special iOS browsers (Bluefy, WebBLE) add the central role only. The other-phone contribution by QR code is the replacement, and the list of received contributions is the "who is connected" display he asked for.
- **Safety:** contributions are only ever added to a hash that already contains 32 bytes from the operating system, so a bad or hostile source cannot weaken the result.

## 2026-12-21 · Every split is verified on the spot

- **Decided:** after a split the app recovers the secret from its own documents (through real QR pictures, with every group of shards) and shows a green tick or a red cross with the reason. Recovery shows a green tick too.
- **Why:** William asked for an integrity check at the end that says it actually worked, and what went wrong if anything can be determined.
- **Limit:** it tests what is in memory, not paper. Above 300 possible groups it tests each run of neighbouring shards instead of all groups.

## 2026-12-21 · Photos are scanned at several sizes

- **Found:** while making the README walk-through, the QR reader (`rqrr`) missed the dense key shard code in page pictures below about 210 dots per inch about half the time, depending on the exact size.
- **Decided:** a photo is tried at nine sizes (including enlarged) with a higher size limit; the live camera cycles through six sizes. Measured after the change: 13 of 15 test pictures between 110 and 300 dots per inch read (before: about half). Very low-resolution pictures can still fail.
- **Open:** try a different or additional QR reader if real phone cameras have trouble.

## 2026-12-21 · Break-glass is a separate sealed set, not a special shard

- **Decided:** a break-glass copy is an independent backup that needs 1 shard and has 1 shard, with its own keys, marked "BREAK-GLASS COPY" on its recovery sheet. Any number (0 to 8) can be made in the same sitting as the normal split. They can protect the same secret or a different one typed into a second box.
- **Why:** William wants a trusted outsider (a lawyer) to be able to open the vault if the owners cannot, with a key completely separate from the combined key, made at the same time, as many as wanted, to be sealed away.
- **Why not a shard:** in Shamir's scheme every share is equal; a share that opens alone what others need two for does not exist. Giving the outsider two ordinary shards would work but ties them to the normal set.
- **Which secret:** the recommended practice is a separate emergency account with its own password where the protected system supports several administrators (use is then logged under its own name and can be revoked alone); the same secret only where there is one password. The app supports both and says so. Source for the practice: general knowledge of cloud and password-manager guidance, `unverified` against current vendor documents.
- **Rejected:** weighted or hierarchical secret sharing (a format change, away from paperback's audited-by-nobody-but-at-least-shared format); a limit of one copy.

## 2026-12-21 · A worked example with real values lives in the repository

- **Decided:** `examples/2-of-3` holds a real backup of a public secret: PDFs, page pictures, QR texts, codewords, and a README whose numbers are computed by the independent Python checker. `./build.sh example` remakes it.
- **Why:** William asked for examples of encryption, decryption, PDFs and all the pages, with 3 keys. Real values let anyone test their own implementation.
- **Cost:** about 4 MB of generated files in the repository, replaced wholesale on each run (keys are random).

## 2026-12-21 · Every PDF carries the full recovery steps, as extra pages of fine print

- **Decided:** each PDF ends with a "how to recover without any software" sheet: byte layouts, the finite-field arithmetic, and the four steps, in plain language (not program code). One page on A4 (main document), two on A5 (key shards).
- **Why:** William asked that every printed page explain, in the fine print or around the edges, the algorithm needed to scan the codes and decrypt, so the paper works even if the app and its website no longer exist.
- **Why extra pages and not the margins:** paperback's page layout is fixed in upstream code and its margins are 5 mm; the full description is about 100 lines. Appending pages leaves upstream's layout untouched. So it is "every document", not literally every sheet of paper: keep the pages of one PDF together.
- **How it is kept honest:** `tools/check_printed_algorithm.py` is a second implementation written only from the sheet. `./build.sh check-paper` recovers fresh backups with it, including the optional signature checks.
- **Rejected:** a link to online documentation (links die); printing source code (William asked for pseudocode, and code is tied to one language).

## 2026-12-21 · Scribbles are mixed with system randomness, never used alone

- **Decided:** "Make a new random secret together" computes `SHA-256(label ‖ 32 system-random bytes ‖ scribble data)`.
- **Why:** William asked for each person to scribble so the key is "very random". Scribbles feel random but carry far less randomness than a 256-bit key needs. Mixing means the result is at least as strong as the device's generator, the scribbles can only add, and each person can see their input went in.
- **Scope:** this makes the *secret*. The keys paperback generates internally (document key, signing key, Shamir coefficients) still come only from the system generator; changing that would mean changing upstream's cryptography.
- **Rejected:** deriving the secret from scribbles alone.

## 2026-12-21 · Proximity is screen-to-camera, not Bluetooth

- **Decided:** shards go from the splitting phone to each holder's phone by showing a QR code that the holder scans ("hand-off"). The share sheet (AirDrop, Quick Share) is the second route, for the finished PDF.
- **Why:** William asked for proximity transfer, Bluetooth if possible. A web page cannot do it: iPhone browsers have no Web Bluetooth, and where it exists (Chrome on Android and desktop) a page can only connect *to* a Bluetooth device, not act as one, so two pages cannot find each other. Web NFC is Android-only and reads tags, not phones. Screen-to-camera works on every phone, needs no radio at all, and is visibly local. (From Claude's knowledge of the browser APIs on 2026-12-21; not re-checked against current browser documentation.)
- **Rejected:** Web Bluetooth, Web NFC; WebRTC between phones (needs a signalling step and a network).

## 2026-12-21 · A static web app, no server; the hotspot idea dropped

- **Decided:** one static page plus WebAssembly, installable as a progressive web app, working offline.
- **Why:** the first idea was one phone acting as hotspot and web server for the others. A browser cannot run a web server, so that needs a native app; and pages served from a plain `http://` address on a local network are not a "secure context", so the camera and offline mode would not work. William dropped the idea the same day.
- **Rejected:** native apps (two code bases, app stores, harder for others to inspect); a hosted service that handles secrets.

## 2026-12-21 · Fork paperback, keep its format and cryptography unchanged

- **Decided:** build on paperback (GPL-3.0-or-later) and touch its library as little as possible (see `CHANGES-FROM-UPSTREAM.md`).
- **Why:** paperback already does what was wanted on paper: quorum shards, signed pages that detect a wrong or forged shard, PDFs with QR codes. Keeping the format means the upstream command-line tool can recover tenon documents, so a secret never depends on this web app alone.
- **Cost accepted:** paperback's v0 format is marked experimental upstream and has no tagged release.
- **Rejected:** writing new cryptography; using `ssss` (a bad share fails silently).

## 2026-12-21 · QR codes are read in Rust

- **Decided:** the `rqrr` library, compiled into the WebAssembly file, reads QR codes from camera frames.
- **Why:** the browser's built-in `BarcodeDetector` is missing on iPhones, and a JavaScript QR library would be the app's only JavaScript dependency. One Rust reader behaves the same everywhere and is covered by the tests.

## 2026-12-21 · Limits

- Secret: at most 4096 bytes. Each ~900 bytes adds a dense QR code to the main document; more than a few is slow to scan by phone.
- Shards: at most 32 per split. A sanity limit for the screen.

## Open

- Name: "tenon" is a working name; not checked against existing projects or trademarks.
- Closed 2026-12-21: the fork is public at github.com/williammunnich/tenon and the app is hosted at williammunnich.github.io/tenon/ (GitHub Pages, `./build.sh publish`).
- Phone-to-phone Bluetooth would need native apps; not planned.
- QR reading of dense key shard codes from poor pictures (see "Photos are scanned at several sizes").
- The walk-through PDFs in `docs/walkthrough` predate the version block on the recovery sheet.
- Not yet tried on real phones. The simulations use desktop browsers (Blink, Gecko, WebKit) with phone-sized windows and pretend cameras.
- A photo taken at a steep angle is not read (the app says so and asks for a flatter photo).
- Holder names on pages: pages carry only short random names, so people must write on the paper whose it is.
- Reading a saved PDF file directly on the same phone (today: scan it from paper or another screen, or use a photo).
