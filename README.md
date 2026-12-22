# tenon

> **Not yet reviewed by a person. Not yet security audited.**
> This code was written with an AI assistant and no human has read it line by line, and no independent security audit has been done. Do not trust it with a secret you cannot afford to lose or leak.
> This notice will be taken off when both are done: a full human review and a security audit. See [AI-DISCLOSURE.md](AI-DISCLOSURE.md).

**Live here: https://williammunnich.github.io/tenon/**

## A short story

Three people own a small technology business together. Everything the business runs on hangs off one password vault, and that vault has one master password.

For years one of them simply knew it. That felt unfair to the other two, who owned just as much of the company and could be locked out of it by a lost phone, a bad week or a falling-out. Writing the password on a card in a drawer was worse: whoever opened the drawer first owned the company.

What they wanted was simple to say:

- **Fair:** no one owner can open the vault alone, and no one owner can keep the others out.
- **Safe from loss:** if one of them loses their piece, the business is not locked out.
- **An emergency door:** if all three are unreachable at once, someone they trust outside the company, such as their lawyer, can still get in, and it is obvious afterwards that they did.

So one afternoon they sit at one table with their phones in airplane mode. They make a new master password together: each one scribbles on the screen and adds something from their own phone, so nobody chose it and nobody could have guessed it. The app cuts the key into three printed pages, one per owner, any two of which open the vault. It also prints sealed emergency copies: one for the lawyer, one for the safe-deposit box, one for a trusted relative. The app checks its own work, shows a green tick, and forgets everything.

Each owner goes home with one sheet of paper. None of them can open the vault alone. Any two can. The envelopes stay sealed unless the day comes.

That is what tenon is for. The same story, step by step with real screens and pages, is the walk-through below.

## TL;DR

tenon is a small web app that turns one secret (a master password, a recovery key) into printed pages with QR codes, so that **several people must come together to use it**: for example any 2 of 3. One person alone learns nothing. It can also make sealed **break-glass copies** for trusted outsiders. It runs entirely in the browser of a phone or laptop (iPhone, Android or computer, in any mix), works offline, sends nothing anywhere and stores nothing. The pages explain in small print how to recover the secret without tenon.

## Walk-through: 3 owners, any 2 can recover, 3 break-glass copies

This is one real run from beginning to end. Every screen below is the app itself, and every PDF it produced is in [docs/walkthrough/pdfs](docs/walkthrough/pdfs). The secret is a throwaway made for this page; it protects nothing.

(These PDFs were made a few hours before the version code was added to the top of the recovery steps; the pages in [examples/2-of-3](examples/2-of-3/README.md) show it.)

How these pictures were made, honestly: one laptop (desktop Chrome, a local copy of the app, 2026-12-21) played every role. Where a phone would point its camera at another screen or at paper, the app was given a picture of that QR code or page through its "Use a photo" button. The app was shown as offline by telling the page it had no network; the laptop itself stayed connected. The run has **not yet been repeated on real phones**.

### 1. Go offline and check this copy

Open the app once while online so the device keeps a copy, then switch on airplane mode. On the **Check** tab, "Run self test" proves this copy works on this device.

<img src="docs/walkthrough/01-check.png" width="420" alt="Check tab with a passed self test">

### 2. Make the secret together

On **Split**, open "Make a new random secret together". Everyone adds something: scribbles, typing, camera noise, and a contribution from each of the other phones (shown as a QR code on their screen and scanned here). All of it is mixed with the device's own random numbers; the list shows what has gone in.

| | |
|---|---|
| <img src="docs/walkthrough/02-randomness.png" width="420" alt="Scribbles, typed text, camera and other-phone inputs"> | <img src="docs/walkthrough/03-mixed-in.png" width="420" alt="The list of everything mixed in: device, scribbles, typing, two phones"> |

### 3. Choose the numbers

"Make secret" fills in the new secret. Three shards, two needed, and three break-glass copies.

<img src="docs/walkthrough/04-secret-and-shards.png" width="420" alt="The new secret, 3 shards, 2 needed, 3 break-glass copies">

### 4. Split, and see that it worked

"Split the secret" makes all the documents and then tests them: it reads every QR code back, opens every shard with its codewords, and recovers the secret from every possible pair. A green tick means it worked; a red cross would say which check failed and why.

| | |
|---|---|
| <img src="docs/walkthrough/05-verified-hand-out.png" width="420" alt="Green verification report and the main document with three key shards"> | <img src="docs/walkthrough/06-break-glass-copies.png" width="420" alt="The three break-glass copies, each with a main document and one key shard"> |

### 5. Hand each owner their shard

Each owner either gets a printed PDF, or scans a hand-off code from the splitting device with their own phone (**Receive** tab), which then builds the same PDF itself. Nothing travels over a network.

| | |
|---|---|
| <img src="docs/walkthrough/07-hand-off-code.png" width="420" alt="A hand-off QR code for key shard 1"> | <img src="docs/walkthrough/08-receive.png" width="420" alt="Receive tab after scanning: key shard received"> |

### 6. The pages

Ten PDFs came out of this run. Click a page to open its PDF. Each PDF ends with the recovery steps in small print.

**The main document** (the encrypted secret; safe to copy) **and the three key shards** (one per owner):

<a href="docs/walkthrough/pdfs/main_document-19afb9rr.pdf"><img src="docs/walkthrough/pages/main_document-19afb9rr.png" width="150" alt="main_document-19afb9rr, page 1"></a> <a href="docs/walkthrough/pdfs/key_shard-19afb9rr-h91g3iwy.pdf"><img src="docs/walkthrough/pages/key_shard-19afb9rr-h91g3iwy.png" width="150" alt="key_shard-19afb9rr-h91g3iwy, page 1"></a> <a href="docs/walkthrough/pdfs/key_shard-19afb9rr-hjtptiny.pdf"><img src="docs/walkthrough/pages/key_shard-19afb9rr-hjtptiny.png" width="150" alt="key_shard-19afb9rr-hjtptiny, page 1"></a> <a href="docs/walkthrough/pdfs/key_shard-19afb9rr-hiu8qana.pdf"><img src="docs/walkthrough/pages/key_shard-19afb9rr-hiu8qana.png" width="150" alt="key_shard-19afb9rr-hiu8qana, page 1"></a>

**Break-glass copy 1, 2 and 3** (each: its own main document and its one key shard, to be sealed in an envelope):

<a href="docs/walkthrough/pdfs/BREAK-GLASS-1-main_document-htoxk6ra.pdf"><img src="docs/walkthrough/pages/BREAK-GLASS-1-main_document-htoxk6ra.png" width="150" alt="BREAK-GLASS-1-main_document-htoxk6ra, page 1"></a> <a href="docs/walkthrough/pdfs/BREAK-GLASS-1-key_shard-htoxk6ra-hwq43pyo.pdf"><img src="docs/walkthrough/pages/BREAK-GLASS-1-key_shard-htoxk6ra-hwq43pyo.png" width="150" alt="BREAK-GLASS-1-key_shard-htoxk6ra-hwq43pyo, page 1"></a> <a href="docs/walkthrough/pdfs/BREAK-GLASS-2-main_document-fg7bwsaw.pdf"><img src="docs/walkthrough/pages/BREAK-GLASS-2-main_document-fg7bwsaw.png" width="150" alt="BREAK-GLASS-2-main_document-fg7bwsaw, page 1"></a> <a href="docs/walkthrough/pdfs/BREAK-GLASS-2-key_shard-fg7bwsaw-h83ocesa.pdf"><img src="docs/walkthrough/pages/BREAK-GLASS-2-key_shard-fg7bwsaw-h83ocesa.png" width="150" alt="BREAK-GLASS-2-key_shard-fg7bwsaw-h83ocesa, page 1"></a> <a href="docs/walkthrough/pdfs/BREAK-GLASS-3-main_document-hm7fycyr.pdf"><img src="docs/walkthrough/pages/BREAK-GLASS-3-main_document-hm7fycyr.png" width="150" alt="BREAK-GLASS-3-main_document-hm7fycyr, page 1"></a> <a href="docs/walkthrough/pdfs/BREAK-GLASS-3-key_shard-hm7fycyr-huef46iy.pdf"><img src="docs/walkthrough/pages/BREAK-GLASS-3-key_shard-hm7fycyr-huef46iy.png" width="150" alt="BREAK-GLASS-3-key_shard-hm7fycyr-huef46iy, page 1"></a>

Then "Finish and forget everything" wipes the splitting device's memory.

### 7. Later: two owners recover the secret

On **Recover**, scan the main document and two key shards (here shards 1 and 3), type each shard's 24 codewords, and the secret is shown, with a green tick because the key fitted and the secret passed its integrity check.

| | |
|---|---|
| <img src="docs/walkthrough/09-recover-codewords.png" width="420" alt="Two scanned key shards waiting for their codewords"> | <img src="docs/walkthrough/10-recovered.png" width="420" alt="The recovered secret with a green tick"> |

### 8. Or: one break-glass holder opens their envelope

The holder of break-glass copy 2 scans its two pages and types its codewords. No one else is needed, and none of the owners' shards are involved.

<img src="docs/walkthrough/11-break-glass-recovered.png" width="420" alt="Break-glass copy 2 recovering the same secret alone">

## Intended use

A small company, co-op or family has a secret that must not depend on one person and must not be lost: the root password of the password vault, the recovery codes of the domain or cloud account, a disk encryption key.

1. The owners meet, open the app, switch to airplane mode, and split the secret, for example into 3 key shards of which 2 are needed.
2. Each owner takes one key shard on paper. The main document (the encrypted secret) can be copied freely.
3. Optionally they make sealed **break-glass copies** for a lawyer or other trusted outsider, who can open the secret alone if the owners cannot.
4. When the secret is needed, enough holders meet, scan their pages, and the app shows it.

It is not meant for secrets you use every day, and not yet for secrets you cannot afford to lose or leak (see the notice above).

## Credit

tenon is a fork of **[paperback](https://github.com/cyphar/paperback) by Aleksa Sarai (cyphar)**. The idea of paper backups with a quorum of key shards, the document format, all of the cryptography and the PDF pages with their QR codes are paperback's work, used here unchanged under its licence, the GNU GPL version 3 or later. tenon adds a browser front end, the hand-off between phones, break-glass copies and the printed recovery steps. If tenon is useful to you, the credit for the hard part goes to paperback. Its own README is kept in [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md), and every change made to its files is listed in [CHANGES-FROM-UPSTREAM.md](CHANGES-FROM-UPSTREAM.md).

The splitting method is Shamir's Secret Sharing (Adi Shamir, "How to Share a Secret", 1979).

tenon is a fork of [paperback](https://github.com/cyphar/paperback) by Aleksa Sarai. paperback does the cryptography and draws the PDFs; tenon adds a web app around it. The name is the working name of the project (a tenon is the tongue of a mortise-and-tenon wood joint: the pieces only hold when they are fitted together).

**Status: experimental.** See "What it does not protect against" below.

## What it does

| Tab | What happens |
|---|---|
| **Split** | Type a secret, or make a new one together (scribbles, typing, camera noise and contributions from other phones, all mixed). Choose how many shards to make and how many are needed, and how many break-glass copies. You get one *main document* (the secret, encrypted) and one *key shard* per person, as PDFs, and a report with a green tick or a red cross saying whether the documents really work. |
| **Receive** | A shard holder points their own phone at the splitting phone's screen and scans a "hand-off" QR code. Their phone builds the PDF itself. No network, Bluetooth or file transfer is involved. |
| **Recover** | Scan the QR codes on the main document and on enough key shards, type each shard's codewords, and the secret is shown. |
| **How** | Explains the idea and the maths in plain words, and shows the complete "recreate it from scratch" steps (the same text that is printed on every PDF). Works offline like the rest. |
| **Check** | Runs the whole process with a throwaway secret, so you can see that this copy works on this device. Also answers "is this the right version for my page?": scan a page and it says correct or incorrect version, and which version to use. |

Example: 3 founders each hold a shard, 2 are needed. Any two of them, with the main document, can recover the secret. One alone learns nothing.

**A worked example with every page and every number** is in [examples/2-of-3](examples/2-of-3/README.md): one secret, three key shards, any two recover it, plus a break-glass set. It shows the PDFs, a picture of each page, how the pages were made (encryption) and how the secret comes back (decryption).

### Making a secret together

"Make a new random secret together" has one pool that everything goes into, together with the device's own random numbers. Any mix of sources can be used, at the same time or one after another:

- **Scribble** on the screen (positions and timing of each point).
- **Type** anything: dice rolls, mashed keys.
- **Camera noise:** the grain of eight camera pictures (only a fingerprint of each picture is kept).
- **Other phones:** each person makes a contribution on their own phone ("Show my contribution") and the splitting phone scans it. The list shows "Phone 1: contribution received", and so on.

Each source can only add randomness, so the result is good if any one source is good. The secret is SHA-256 over a label, 32 random bytes from the device, and all contributions (code: `generate_secret` in `pkg/tenon-web/src/session.rs`, `packEntropy` in `web/app.js`).

**About Bluetooth:** a web page cannot connect two phones over Bluetooth. iPhone browsers have no Bluetooth access at all, and on Android and computers a page can only talk to accessories, not to another phone's browser. So every link between devices in tenon is a QR code on one screen and a camera on the other. That works between iPhone, Android and computers in any mix and needs no pairing and no radio.

### The "did it work" check

Right after a split, the app tests every set it made (the key shards and each break-glass copy): the PDFs exist, every QR code reads back from a picture, every shard opens with its codewords, every possible group of shards gives back exactly the secret (for very large splits, a fixed selection of groups), and one shard too few is refused. The result is a green tick, or a red cross with the failed check and the reason. It tests the documents in the device's memory, not paper: to check a printout, scan it in the Recover tab (code: `verify_backup` in `session.rs`).

### Break-glass copies

A break-glass copy lets one trusted holder (a lawyer, say) open a secret alone, for the day the shard holders cannot meet. In "Split", open "Break-glass copies" and choose how many to make.

- Each copy is a **completely separate set**: its own random keys, its own main document, one key shard. It shares nothing with the normal key shards or with the other copies, and its pages are marked "BREAK-GLASS COPY". It is not a special Shamir share: one ordinary share can never open a secret that needs several.
- **Which secret goes in it?** If the system you are protecting allows more than one administrator, create a separate emergency account and type its password into "A different secret for the break-glass copies". Its use then shows in the logs under its own name, and it can be cancelled without changing the main secret. If the system has only one password, leave that box empty and the copies protect the same secret.
- Whoever holds both pages of a copy can open it. Keep them in a sealed, signed envelope, write down every opening, and consider cutting the codewords off the key shard for a second person.

**Every PDF ends with a "how to recover without any software" sheet** in small print: the complete steps, in plain language, for reading the QR codes and decrypting the secret with any programming language. If tenon, paperback and every website are gone, the paper still explains itself. The sheet's text is `pkg/tenon-web/src/recovery_sheet.txt`, and `./build.sh check-paper` proves it is correct (see "Run, test, build").

Documents are in paperback's format ("v0"): PDFs made here can be recovered with the paperback command-line tool, and the other way round.

### Mistakes the app guards against

Found by simulation ([docs/simulations/README.md](docs/simulations/README.md)) and fixed on 2026-12-21:

- **Tapping Split twice.** Once a secret is split, the secret and the numbers are locked until you tap "Finish and forget everything". A second tap can no longer replace shards that were already handed out.
- **Forgetting by accident.** Both red "forget" buttons need a second tap, and the first tap says how many documents were never saved or handed off.
- **Closing or reloading the page.** The browser asks first while the page holds unsaved documents or a recovery in progress. Nothing is ever stored, so a reload still loses everything if you confirm.
- **Losing track.** Each document shows a tick once it was saved, shared or shown as a QR code.
- **Unclear numbers.** Under the number boxes the app says in plain words what they mean ("Any 2 of the 3 holders together can open the secret; 1 alone cannot. Up to 1 key shard can be lost and it still works."), and warns about 1-needed and all-needed choices.
- **Typing slips in codewords.** Capitals, line breaks, commas and numbering are accepted. A misspelled word is named with its position and close real words; a missing or extra word is counted; codewords of another shard are recognised as such.
- **Wrong code in the wrong place.** Each scanner says what it was shown instead (a printed page in Receive, a hand-off code in Recover, a version code, a randomness contribution) and where that belongs. Recover also accepts hand-off codes.
- **Pages of different backups mixed together.** Refused with both backup names, and a shard scanned by mistake can be removed.
- **No camera, or camera blocked.** The message says why in plain words and how to go on with a photo or typed text. "Use a photo" can also pick an existing picture.

### What the app never does

- **It never sends anything.** There is no network code in the app, and the page's Content Security Policy (in `web/index.html`) makes the browser block any connection except loading the app's own files.
- **It never stores anything.** No cookies, no local storage. Secrets and PDFs exist only in the page's memory; close the tab and they are gone. PDFs are saved only when you tap "Save PDF" or "Share".
- The one thing kept on the device is a copy of the app's own files, so it opens in airplane mode (`web/sw.js`).

### What it does not protect against

- **A compromised phone or browser.** The device that runs "Split" or "Recover" holds the whole secret in memory. For high-value secrets, use an offline computer and a written ceremony.
- **The person splitting.** Whoever runs "Split" sees the secret.
- **Cameras.** A photo of a key shard page is that shard. A hand-off code on screen is a whole shard too.
- **Files left on the device that split.** If the person splitting saves several key shard PDFs on their own device to print them, that device (and its Downloads folder, trash and any cloud backup) holds enough to open the secret until the files are deleted. The app warns when this happens. Safer: each holder scans their shard with "Hand off by QR", or each page is printed straight away and the file deleted.
- **The keyboard and the clipboard.** A secret typed on a phone goes through the phone's keyboard app, and a copied secret can be read by other apps and may sync to other devices. A secret made in the app ("Make a new random secret together") is never typed.
- **Printers.** Many printers and print services keep a copy of what they print. Use a simple printer on a cable if the secret matters.
- **A bad printout.** The green "it worked" check tests the documents in the device's memory, not the paper. After printing, scan each page once in the Recover tab (a key shard shows as "unlocked" when its code and codewords are readable), then tap "Forget everything".
- **Quiet recovery.** Any group that reaches the needed number can recover without the others knowing. The pages keep no record of use. If you need to know when a secret was used, the protected system has to log it.
- **Removing a holder.** Old shards keep working. To take someone out, change the secret itself and split the new one.
- **A changing format.** In plain words: the way tenon writes a secret onto paper may change in a later version, and a later version might then not read pages made today. Two things protect you:
  1. **Every page says which version made it.** The recovery steps on each PDF start with "MADE WITH tenon 0.1.0 (paper format: paperback-v0)" and a small QR code. In any copy of the app, open **Check**, find "Is this the right version for my page?" and scan that code. It answers with a green "You are in the correct version", or a red "You are in the incorrect version" that names the version to use and where to get it (this repository, tag `v<version>`).
  2. **Keep the version you used.** When you make shards, save that version of tenon (download this repository at its tag, or keep the `dist/` folder with its `SHA256SUMS`) next to the paper.

  And if no version of the app can be found at all, the recovery steps printed on the pages are enough to rebuild the secret by hand or with a small program.

## How the pieces fit

```
web/                    the page: HTML, CSS, JavaScript (no framework, no dependencies)
  index.html              the five screens: Split, Receive, Recover, How, Check
  app.js                  what the buttons do; calls into the Rust code
  sw.js                   offline copy of the app's files
pkg/tenon-web/          Rust code compiled to WebAssembly for the page
  src/session.rs          all the logic: split, break-glass, verify, recover, hand-off,
                          QR reading, version check, the recovery sheet on the PDFs
  src/bindings.rs         thin layer the page calls
  src/recovery_sheet.txt  the recovery steps printed at the end of every PDF
  tests/round_trip.rs     tests
  examples/make_example.rs  writes the worked example (run by ./build.sh example)
  examples/scan_pgm.rs    developer check: read QR codes from a rendered PDF page
  examples/               also: dump_vectors.rs (test data), sample_pdfs.rs (PDFs to look at)
tools/
  check_printed_algorithm.py  independent Python check of the printed recovery steps
  explain_example.py          writes examples/2-of-3/README.md with every number computed
  simulate/                   device simulations (run by ./build.sh simulate):
    run.py                      starts the browsers, collects and prints the results
    server.py                   test server: serves dist/, carries pictures between "devices"
    driver.js                   operates the page like a person; one function per scenario
examples/2-of-3/        worked example: PDFs, page pictures, values, step-by-step numbers
pkg/paperback-core/     upstream paperback library (cryptography, PDF drawing)
src/                    upstream paperback command-line tool (unchanged)
build.sh                test / build / serve / check-paper / example / simulate / publish / clean
dist/                   the built app (made by build.sh, not in git)
docs/
  decisions.md            why things are the way they are
  simulations/            what the simulations found, the fixes, and both full result tables
  walkthrough/            screenshots and PDFs of the run shown at the top of this README
  UPSTREAM-README.md      paperback's own README
```

The flow when someone taps "Split": `app.js` → `BackupSet` in `bindings.rs` → `make_backup` in `session.rs` → paperback-core (`Backup::new`, `to_pdf`). Recovery is the same in reverse through `RecoverySession` / `Recovery`.

Cryptography (all upstream, see `DESIGN.md`): the secret is encrypted with ChaCha20-Poly1305 under a random key; the key is split with Shamir's Secret Sharing; every page is signed with Ed25519 so altered or mixed-up pages are detected; each shard is encrypted with its own 24 codewords.

Added by tenon:
- **Hand-off codes** (`TENON1 S ...` / `TENON1 M ...`, and `GS` / `GM` for break-glass documents): a shard or main document packed into QR text for screen-to-camera transfer. Never printed.
- **Scribble secrets**: `SHA-256(label ‖ 32 system-random bytes ‖ scribble data)`. System randomness is always included, so scribbles can only add randomness.
- **Recovery sheet**: one or two extra pages of fine print at the end of every PDF (see above).
- **QR reading** in Rust (the `rqrr` library), so there is no JavaScript dependency.

Every change to upstream files is listed in [CHANGES-FROM-UPSTREAM.md](CHANGES-FROM-UPSTREAM.md).

## Set up

You need:

1. **Rust** with the WebAssembly target:
   ```
   rustup target add wasm32-unknown-unknown
   ```
2. **wasm-bindgen** command-line tool, exactly version 0.2.130 (it must match `pkg/tenon-web/Cargo.toml`):
   ```
   cargo install wasm-bindgen-cli --version 0.2.130 --locked
   ```
3. **python3**, only for `./build.sh serve`.

If Rust on your machine needs special settings (a `PATH`, `RUSTUP_HOME`), put `export` lines in a file named `.local-env.sh` next to `build.sh`. The script reads it if present; git ignores it.

## Run, test, build

```
./build.sh test     # all Rust tests (upstream's and tenon's)
./build.sh build    # build the app into dist/
./build.sh serve    # build, then open http://localhost:8377
./build.sh check-paper   # prove the recovery steps printed on the PDFs work
./build.sh example       # remake the worked example in examples/2-of-3
./build.sh simulate      # drive the app in Chrome, Firefox and Safari like people would
./build.sh publish       # build and put the app on the public website
./build.sh clean    # delete dist/ and target/
```

`check-paper` makes fresh backups and recovers them with `tools/check_printed_algorithm.py`, a separate Python program that shares no code with tenon or paperback and follows only the printed steps. It needs `python3 -m pip install cryptography`. Run it whenever `recovery_sheet.txt` changes.

`example` replaces `examples/2-of-3` with a fresh backup of the public example secret: PDFs, page pictures and a README in which every number is computed by `tools/explain_example.py`. It needs `pdftoppm` (`brew install poppler`) and the Python package `cryptography`.

`simulate` opens the built app in the Google Chrome, Firefox and Safari installed on this Mac and operates it by script: three-device meetings (one splits, one receives a shard from the other's screen, one recovers from pictures of the pages), then mistakes, poor pictures, missing cameras and accidental reloads. It prints every check that failed and exits with an error if any did. `./build.sh simulate --only firefox` runs part of it; `--out FILE.md` writes the full table. What it covers and what it cannot: [docs/simulations/README.md](docs/simulations/README.md). It needs `pdftoppm` and `pdftotext` (`brew install poppler`).

Look at the printed pages: the PDFs in `examples/2-of-3`, or `cargo run -p tenon-web --example sample_pdfs -- some-folder` for a throwaway backup's PDFs.

Check real paper: render a PDF page to a picture and scan it with the same reader the app uses.

```
pdftoppm -gray -r 150 key_shard-xxxx-hyyyy.pdf page
cargo run -p tenon-web --example scan_pgm -- page-1.pgm
```

## Deploy

`dist/` is a folder of static files. Put it on any web host that serves **HTTPS** (browsers only allow the camera and offline mode on HTTPS or `localhost`). Nothing runs on the server.

After it has been opened once, the app works offline. On a phone, use "Add to Home Screen" to keep it like an app.

To check a hosted copy against the source: build it yourself and compare `dist/SHA256SUMS` with the files the host serves.

The app is hosted on GitHub Pages: **https://williammunnich.github.io/tenon/** (live since 2026-12-21).

`./build.sh publish` builds the app and replaces the site with the new build (it force-pushes a one-commit `gh-pages` branch that holds only the contents of `dist/`; no GitHub Actions workflow is used). It prints the source commit it was built from; that commit is also in the `gh-pages` commit message, so anyone can rebuild it and compare `SHA256SUMS`.

Git remotes: `origin` is the public fork, https://github.com/williammunnich/tenon (branch `tenon`). `upstream` is paperback, https://github.com/cyphar/paperback, for fetching only.

## Using it on phones

- Open the app once while online, then **turn on airplane mode** before entering a real secret. The app shows a warning while the device is online.
- Hand-off: on the splitting phone tap "Hand off by QR" next to a shard; the holder opens **Receive** on their phone and scans the screen. Hand each shard only to its holder.
- Recovery needs the camera close to the page: the codes are dense. If live scanning struggles, use "Use a photo".
- Phones cannot talk to each other over Bluetooth from a web page (iPhones have no Web Bluetooth; on Android a page cannot act as a Bluetooth device). Screen-to-camera is the proximity method. See `docs/decisions.md`.

## How this was made

This fork's code, tests and documentation were written by an AI assistant (Claude, by Anthropic) in conversation with William Munnich, who prompted and directed the work. Details, and what that means for trust, are in [AI-DISCLOSURE.md](AI-DISCLOSURE.md). Files written this way say so in their header (`@author Claude (Anthropic), written for and prompted by William Munnich`), and the commits carry a `Co-Authored-By: Claude` line.

## License

GNU General Public License, version 3 or later, the same as paperback. See `COPYING`. No warranty.

- paperback: Copyright (C) 2018-2022 Aleksa Sarai
- tenon additions: Copyright (C) 2026 William Munnich

paperback's own README is kept at [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md).
