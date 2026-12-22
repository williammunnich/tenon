# AI disclosure

tenon is open about how it was written, so you can decide how far to trust it.

## What was written by AI

Everything this fork adds to paperback was written by **Claude** (an AI assistant made by Anthropic, model "Claude Fable 5.2", used through the Claude Code tool), in a conversation with **William Munnich** on 2026-12-21. William gave the goals and made the decisions; Claude wrote the code, the tests, the comments and the documents, ran the tests, and tried the app in a desktop browser.

That covers:

- `pkg/tenon-web/` (all files)
- `web/` (all files)
- `tools/` (all files)
- `build.sh`, `README.md`, `AI-DISCLOSURE.md`, `CHANGES-FROM-UPSTREAM.md`, `docs/decisions.md`
- `pkg/paperback-core/src/v0/pdf/payloads.rs`
- the two small edits to upstream files listed in `CHANGES-FROM-UPSTREAM.md`

Each of these files says so in its header: `@author Claude (Anthropic), written for and prompted by William Munnich`. Commits made in these sessions end with `Co-Authored-By: Claude`.

## What was not written by AI here

The cryptography and the PDF layout are **paperback**, by Aleksa Sarai and its contributors: everything in `pkg/paperback-core/` and `src/` except the items above. This fork does not change how secrets are encrypted, split, signed or recovered. How paperback itself was written is a question for that project.

## What has and has not been checked

| Check | Done? |
|---|---|
| Automated tests pass (`./build.sh test`) | Yes, 2026-12-21 |
| App tried in desktop Chrome: self test, split, hand-off code, recover | Yes, 2026-12-21, by Claude |
| QR codes on real paperback PDF pages are read by tenon's reader | Yes, from rendered pages at 150 dpi, 2026-12-21 |
| The recovery steps printed on the PDFs recover real backups (`./build.sh check-paper`) | Yes, 2026-12-21: 2-of-3, 3-of-5 sealed, 1-of-1, 5-of-7, every shard combination |
| Tried on an iPhone or Android phone, with a real camera | **No** |
| Line-by-line review by a person | **No** |
| Independent security audit | **No** |

Until a person has reviewed the code, treat it as unreviewed. An AI can write code that looks right and is wrong. The parts most worth a human review are short: `pkg/tenon-web/src/session.rs` (about 600 lines) and `web/app.js`.

## If you contribute

Say in your commit or pull request if an AI tool wrote part of it, and which one.
