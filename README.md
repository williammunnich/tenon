# tenon

> **Not yet reviewed by a person. Not yet security audited.**
> This code was written with an AI assistant and no human has read it line by line, and no independent security audit has been done. Do not trust it with a secret you cannot afford to lose or leak.
> This notice will be taken off when both are done: a full human review and a security audit. See [AI-DISCLOSURE.md](AI-DISCLOSURE.md).

**Live here: https://williammunnich.github.io/tenon/**

## TL;DR

tenon is a small web app that turns one secret (a master password, a recovery key) into printed pages with QR codes, so that **several people must come together to use it**: for example any 2 of 3. One person alone learns nothing. It runs entirely in the browser of a phone or laptop, works offline, sends nothing anywhere and stores nothing. The pages explain in small print how to recover the secret without tenon.

## Screenshots

The app (taken from the live site in desktop Chrome on 2026-12-21, with the public example secret):

| Split | Hand out |
|---|---|
| <img src="docs/screenshots/1-split.jpg" width="400" alt="Split tab: the secret and how many shards"> | <img src="docs/screenshots/2-hand-out.jpg" width="400" alt="The main document, three key shards and a break-glass copy, each with Save, Share and Hand off buttons"> |

| Recover | How it works |
|---|---|
| <img src="docs/screenshots/3-recover.jpg" width="400" alt="Recover tab: scan the pages"> | <img src="docs/screenshots/4-how.jpg" width="400" alt="How tab: the maths explained with a small example"> |

The paper it makes (from the worked example in [examples/2-of-3](examples/2-of-3/README.md), where every page is shown):

| Main document | Key shard | Recovery steps on the last pages |
|---|---|---|
| <img src="examples/2-of-3/pages/main_document-1.png" width="260" alt="Main document page"> | <img src="examples/2-of-3/pages/key_shard_1-1.png" width="260" alt="Key shard page"> | <img src="examples/2-of-3/pages/main_document-2.png" width="260" alt="Recovery steps page"> |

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
| **Split** | Type a secret, or make a new one together by scribbling on the screen. Choose how many shards to make and how many are needed. You get one *main document* (the secret, encrypted) and one *key shard* per person, as PDFs. |
| **Receive** | A shard holder points their own phone at the splitting phone's screen and scans a "hand-off" QR code. Their phone builds the PDF itself. No network, Bluetooth or file transfer is involved. |
| **Recover** | Scan the QR codes on the main document and on enough key shards, type each shard's codewords, and the secret is shown. |
| **How** | Explains the idea and the maths in plain words, and shows the complete "recreate it from scratch" steps (the same text that is printed on every PDF). Works offline like the rest. |
| **Check** | Runs the whole process with a throwaway secret, so you can see that this copy works on this device. |

Example: 3 founders each hold a shard, 2 are needed. Any two of them, with the main document, can recover the secret. One alone learns nothing.

**A worked example with every page and every number** is in [examples/2-of-3](examples/2-of-3/README.md): one secret, three key shards, any two recover it, plus a break-glass set. It shows the PDFs, a picture of each page, how the pages were made (encryption) and how the secret comes back (decryption).

### Break-glass copies

A break-glass copy lets one trusted holder (a lawyer, say) open a secret alone, for the day the shard holders cannot meet. In "Split", open "Break-glass copies" and choose how many to make.

- Each copy is a **completely separate set**: its own random keys, its own main document, one key shard. It shares nothing with the normal key shards or with the other copies, and its pages are marked "BREAK-GLASS COPY". It is not a special Shamir share: one ordinary share can never open a secret that needs several.
- **Which secret goes in it?** If the system you are protecting allows more than one administrator, create a separate emergency account and type its password into "A different secret for the break-glass copies". Its use then shows in the logs under its own name, and it can be cancelled without changing the main secret. If the system has only one password, leave that box empty and the copies protect the same secret.
- Whoever holds both pages of a copy can open it. Keep them in a sealed, signed envelope, write down every opening, and consider cutting the codewords off the key shard for a second person.

**Every PDF ends with a "how to recover without any software" sheet** in small print: the complete steps, in plain language, for reading the QR codes and decrypting the secret with any programming language. If tenon, paperback and every website are gone, the paper still explains itself. The sheet's text is `pkg/tenon-web/src/recovery_sheet.txt`, and `./build.sh check-paper` proves it is correct (see "Run, test, build").

Documents are in paperback's format ("v0"): PDFs made here can be recovered with the paperback command-line tool, and the other way round.

### What the app never does

- **It never sends anything.** There is no network code in the app, and the page's Content Security Policy (in `web/index.html`) makes the browser block any connection except loading the app's own files.
- **It never stores anything.** No cookies, no local storage. Secrets and PDFs exist only in the page's memory; close the tab and they are gone. PDFs are saved only when you tap "Save PDF" or "Share".
- The one thing kept on the device is a copy of the app's own files, so it opens in airplane mode (`web/sw.js`).

### What it does not protect against

- **A compromised phone or browser.** The device that runs "Split" or "Recover" holds the whole secret in memory. For high-value secrets, use an offline computer and a written ceremony.
- **The person splitting.** Whoever runs "Split" sees the secret.
- **Cameras.** A photo of a key shard page is that shard. A hand-off code on screen is a whole shard too.
- **Removing a holder.** Old shards keep working. To take someone out, change the secret itself and split the new one.
- **A changing format.** paperback's v0 format may change upstream. Keep a copy of this exact version (the `dist/` folder and its `SHA256SUMS`) with your shards.

## How the pieces fit

```
web/                    the page: HTML, CSS, JavaScript (no framework, no dependencies)
  index.html              the four screens
  app.js                  what the buttons do; calls into the Rust code
  sw.js                   offline copy of the app's files
pkg/tenon-web/          Rust code compiled to WebAssembly for the page
  src/session.rs          all the logic: split, recover, hand-off, QR reading
  src/bindings.rs         thin layer the page calls
  src/recovery_sheet.txt  the recovery steps printed at the end of every PDF
  tests/round_trip.rs     tests
  examples/scan_pgm.rs    developer check: read QR codes from a rendered PDF page
  examples/               also: dump_vectors.rs (test data), sample_pdfs.rs (PDFs to look at)
tools/check_printed_algorithm.py   independent check of the printed recovery steps
pkg/paperback-core/     upstream paperback library (cryptography, PDF drawing)
src/                    upstream paperback command-line tool (unchanged)
build.sh                test / build / serve / clean
dist/                   the built app (made by build.sh, not in git)
docs/                   decisions, upstream's README
```

The flow when someone taps "Split": `app.js` → `BackupSet` in `bindings.rs` → `make_backup` in `session.rs` → paperback-core (`Backup::new`, `to_pdf`). Recovery is the same in reverse through `RecoverySession` / `Recovery`.

Cryptography (all upstream, see `DESIGN.md`): the secret is encrypted with ChaCha20-Poly1305 under a random key; the key is split with Shamir's Secret Sharing; every page is signed with Ed25519 so altered or mixed-up pages are detected; each shard is encrypted with its own 24 codewords.

Added by tenon:
- **Hand-off codes** (`TENON1 S ...` / `TENON1 M ...`): a shard or main document packed into QR text for screen-to-camera transfer. Never printed.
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
./build.sh publish       # build and put the app on the public website
./build.sh clean    # delete dist/ and target/
```

`check-paper` makes fresh backups and recovers them with `tools/check_printed_algorithm.py`, a separate Python program that shares no code with tenon or paperback and follows only the printed steps. It needs `python3 -m pip install cryptography`. Run it whenever `recovery_sheet.txt` changes.

`example` replaces `examples/2-of-3` with a fresh backup of the public example secret: PDFs, page pictures and a README in which every number is computed by `tools/explain_example.py`. It needs `pdftoppm` (`brew install poppler`) and the Python package `cryptography`.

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
