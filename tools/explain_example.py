#!/usr/bin/env python3
# explain_example.py: writes examples/2-of-3/README.md, the worked example
# that shows every number of one real 2-of-3 backup: how the pages were made
# (encryption) and how the secret comes back (decryption).
#
# Project: tenon (fork of paperback).
#
# How: it reads values.json (written by the make_example Rust program: only
# what is printed on the pages, plus the example secret for comparison) and
# works through recovery with the functions of check_printed_algorithm.py,
# the independent Python version of the steps printed on every PDF. So the
# numbers in the README are computed, never typed in by hand, and the script
# stops with an error if recovery does not give the example secret.
#
# @usage  ./build.sh example       (the normal way)
#         python3 tools/explain_example.py WORDLIST FOLDER
# @param  WORDLIST  path to the BIP-39 English word list (2048 lines)
# @param  FOLDER    the example folder; must hold values.json; README.md is
#                   written into it
# @exit   0 on success; an exception (non-zero) if any check fails
#
# Needs the Python package "cryptography", like check_printed_algorithm.py.
#
# @author Claude (Anthropic), written for and prompted by William Munnich
# @date Last edited 2026-12-21

import glob
import json
import os
import sys

# The checker sits next to this file; import its steps instead of copying them.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import check_printed_algorithm as steps  # noqa: E402


def hexs(data):
    """@param data: bytes
    @return: the bytes as lower-case hexadecimal text"""
    return data.hex()


def h32(number):
    """@param number: a 32-bit number
    @return: the number as 8 hexadecimal digits"""
    return "%08x" % number


def shorten(text, keep=28):
    """Shortens a long run of digits for display.

    @param text: the full text
    @param keep: how many characters to keep at each end
    @return: the text, with the middle replaced by its length if it is long
    """
    if len(text) <= 2 * keep + 10:
        return text
    return "%s ... (%d digits in all) ... %s" % (text[:keep], len(text) - 1, text[-keep:])


def page_pictures(folder, stem):
    """Finds the page pictures of one PDF, in page order.

    @param folder: the example folder
    @param stem: the PDF's file name without ".pdf"
    @return: list of paths relative to the folder, e.g. "pages/key_shard_1-1.png"
    """
    paths = sorted(glob.glob(os.path.join(folder, "pages", stem + "-*.png")))
    return ["pages/" + os.path.basename(path) for path in paths]


def picture_row(folder, stem):
    """@param folder: the example folder
    @param stem: the PDF's file name without ".pdf"
    @return: Markdown showing every page of that PDF side by side"""
    return " ".join('<img src="%s" width="230" alt="%s">' % (path, path) for path in page_pictures(folder, stem))


def weights_for(shards):
    """Step 3 of the sheet: the weight W of each shard in a group.

    @param shards: opened shards (results of step2_open_key_shard)
    @return: list of 32-bit numbers, one per shard, in the same order
    """
    result = []
    for i, shard in enumerate(shards):
        w = 1
        for k, other in enumerate(shards):
            if k != i:
                w = steps.field_multiply(w, steps.field_multiply(other["X"], steps.field_inverse(other["X"] ^ shard["X"])))
        result.append(w)
    return result


def main():
    """Works through the example and writes README.md.

    @return: process exit status (0 = written)
    """
    wordlist_path, folder = sys.argv[1], sys.argv[2]
    with open(wordlist_path, encoding="utf-8") as handle:
        wordlist = handle.read().split()
    assert len(wordlist) == 2048, "the word list must have 2048 words"
    with open(os.path.join(folder, "values.json"), encoding="utf-8") as handle:
        normal, glass = [json.loads(line) for line in handle if line.startswith("{")]

    secret = bytes.fromhex(normal["secret_hex"])

    # ---- the normal 2-of-3 set ----
    main_doc = steps.step1_read_main_document(normal["main"])
    opened = [steps.step2_open_key_shard(s["qr"], s["codewords"], wordlist) for s in normal["shards"]]
    assert main_doc["N"] == 2 and len(opened) == 3, "the example must be 2-of-3"

    # Recover with shards 1 and 3 (any two would do).
    used = [opened[0], opened[2]]
    steps.optional_checks(main_doc, used)
    w = weights_for(used)
    key_d = steps.step3_rebuild_shared_key_data(used)
    recovered = steps.step4_decrypt(main_doc, key_d)
    assert recovered == secret, "shards 1 and 3 did not give the example secret"
    for pair in ((0, 1), (1, 2)):
        other = steps.step4_decrypt(main_doc, steps.step3_rebuild_shared_key_data([opened[pair[0]], opened[pair[1]]]))
        assert other == secret, "another pair of shards did not give the example secret"

    # The straight line behind the first 4 bytes: height = A0 + A1 * position.
    # A0 is the height at position 0 (the secret part); A1 is the slope,
    # worked out from two points: (Y1 + Y3) / (X1 + X3), where + is XOR.
    a0 = steps.field_multiply(used[0]["Y"][0], w[0]) ^ steps.field_multiply(used[1]["Y"][0], w[1])
    a1 = steps.field_multiply(used[0]["Y"][0] ^ used[1]["Y"][0], steps.field_inverse(used[0]["X"] ^ used[1]["X"]))
    for shard in opened:
        assert a0 ^ steps.field_multiply(a1, shard["X"]) == shard["Y"][0], "a shard is not on the line"
    kd_first = a0.to_bytes(4, "little")

    # ---- the break-glass set ----
    glass_doc = steps.step1_read_main_document(glass["main"])
    glass_shard = steps.step2_open_key_shard(glass["shards"][0]["qr"], glass["shards"][0]["codewords"], wordlist)
    assert glass_doc["N"] == 1, "the break-glass set must need 1 shard"
    steps.optional_checks(glass_doc, [glass_shard])
    glass_secret = steps.step4_decrypt(glass_doc, steps.step3_rebuild_shared_key_data([glass_shard]))
    assert glass_secret == secret, "the break-glass set did not give the example secret"

    L = []
    add = L.append
    add("# Worked example: one secret, three key shards, any two recover it")
    add("")
    add("<!-- Generated by tools/explain_example.py (run: ./build.sh example). Do not edit by hand. -->")
    add("")
    add("This folder holds one real tenon backup, with every page and every number, so you can see")
    add("exactly what is made and check the recovery yourself. It also holds a break-glass set for a")
    add("fourth, trusted person.")
    add("")
    add("**The secret is public on purpose: `%s`. These pages protect nothing.**" % secret.decode())
    add("")
    add("The numbers below were computed by `tools/explain_example.py`, which uses an independent Python")
    add("version of the recovery steps (`tools/check_printed_algorithm.py`), not tenon's own code.")
    add("Keys are random, so running `./build.sh example` again replaces everything here with a new backup.")
    add("")
    add("## What is in this folder")
    add("")
    add("| File | What it is | Who holds it |")
    add("|---|---|---|")
    add("| `main_document.pdf` | The secret, encrypted. Backup name `%s`. | Anyone; copies are harmless |" % normal["document_id"])
    for index, shard in enumerate(normal["shards"]):
        add("| `key_shard_%d.pdf` | Key shard `%s` | Person %d |" % (index + 1, shard["id"], index + 1))
    add("| `break_glass_main_document.pdf` | A second, separate encryption of the same secret. Backup name `%s`. | The break-glass holder |" % glass["document_id"])
    add("| `break_glass_key_shard.pdf` | The one key shard of the break-glass set, `%s` | The break-glass holder (codewords can go to someone else) |" % glass["shards"][0]["id"])
    add("| `values.json` | Everything printed on the pages as text: QR code contents and codewords | Nobody; it is here so programs can check the example |")
    add("| `pages/` | A picture of every page of every PDF | |")
    add("")
    add("## The pages")
    add("")
    add("### Main document (A4, 2 pages: the document, then the recovery steps)")
    add("")
    add(picture_row(folder, "main_document"))
    add("")
    for index in range(3):
        add("### Key shard %d (A5, 3 pages: the shard, then the recovery steps)" % (index + 1))
        add("")
        add(picture_row(folder, "key_shard_%d" % (index + 1)))
        add("")
    add("### Break-glass main document and key shard")
    add("")
    add(picture_row(folder, "break_glass_main_document"))
    add("")
    add(picture_row(folder, "break_glass_key_shard"))
    add("")
    add("## What is printed on the pages")
    add("")
    add("All numbers from here on are hexadecimal unless they are QR code text. Full values are in `values.json`.")
    add("")
    for index, text in enumerate(normal["main"]):
        add("- Main document, QR code %d of %d: `%s`" % (index + 1, len(normal["main"]), shorten(text)))
    for index, shard in enumerate(normal["shards"]):
        add("- Key shard %d, QR code: `%s`" % (index + 1, shorten(shard["qr"])))
        add("  - Codewords: `%s`" % shard["codewords"])
    add("")
    add("## Encryption: how these pages were made")
    add("")
    add("1. **A random document key.** The app drew 32 random bytes, `KEY_D`:")
    add("   `%s`" % hexs(key_d))
    add("2. **A signing key pair.** It also drew an Ed25519 key pair. The public half, `PUB`, is on every page:")
    add("   `%s`" % hexs(main_doc["PUB"]))
    add("3. **Encrypt the secret.** ChaCha20-Poly1305 with `KEY_D` and the random nonce `%s` turned the" % hexs(main_doc["NONCE_D"]))
    add("   %d-byte secret into %d bytes (the last 16 are the tag that detects a wrong key or a changed page):" % (len(secret), len(main_doc["CIPHER_D"])))
    add("   `%s`" % hexs(main_doc["CIPHER_D"]))
    add("   That, with `PUB` and a signature, is the main document.")
    add("4. **Split the key.** `KEY_D` (with a 7-byte label in front and the signing key behind it, %d bytes in all)" % used[0]["L"])
    add("   was cut into %d numbers of 4 bytes each. For **each** number the app drew a random straight line" % len(used[0]["Y"]))
    add("   whose height at position 0 is that number. Each shard got a random position `X` and the height `Y` of every line there.")
    add("")
    add("   The line for the first number, `height = A0 + A1 * position` (in GF(2^32), where `+` is XOR):")
    add("")
    add("   | | Value |")
    add("   |---|---|")
    add("   | `A0`, the secret part (bytes `%s` read last byte first) | `%s` |" % (hexs(kd_first), h32(a0)))
    add("   | `A1`, the random slope | `%s` |" % h32(a1))
    add("")
    add("   | Shard | Position `X` | Height `Y[0]` = `A0 + A1 * X` |")
    add("   |---|---|---|")
    for index, shard in enumerate(opened):
        add("   | %d | `%s` | `%s` |" % (index + 1, h32(shard["X"]), h32(shard["Y"][0])))
    add("")
    add("   One row alone fits a line through every possible `A0`, so one shard says nothing about the key.")
    add("5. **Encrypt each shard.** Each shard got its own random 32-byte key, printed as its 24 codewords,")
    add("   and was encrypted with it. The result is the shard's QR code.")
    add("")
    add("## Decryption: getting the secret back with shards 1 and 3")
    add("")
    add("These are Steps 1 to 4 of the recovery text printed at the end of every PDF.")
    add("")
    add("### Step 1: read the main document")
    add("")
    add("Turn the QR text (a decimal number after the leading `9`) into bytes, drop the 5-byte part header, and split the fields:")
    add("")
    add("| Field | Value |")
    add("|---|---|")
    add("| `N`, shards needed | `%d` |" % main_doc["N"])
    add("| `NONCE_D` | `%s` |" % hexs(main_doc["NONCE_D"]))
    add("| `CIPHER_D` | `%s` |" % hexs(main_doc["CIPHER_D"]))
    add("| `PUB` | `%s` |" % hexs(main_doc["PUB"]))
    add("")
    add("### Step 2: open key shards 1 and 3 with their codewords")
    add("")
    add("The 24 words are 24 numbers of 11 bits: 256 bits of key and 8 check bits.")
    add("")
    for label, shard in (("1", used[0]), ("3", used[1])):
        add("**Shard %s**" % label)
        add("")
        add("| Field | Value |")
        add("|---|---|")
        add("| `X` | `%s` |" % h32(shard["X"]))
        add("| `Y` (%d numbers) | `%s` |" % (len(shard["Y"]), " ".join(h32(y) for y in shard["Y"])))
        add("| shards needed | `%d` |" % shard["threshold"])
        add("| `L`, length of the shared data | `%d` bytes |" % shard["L"])
        add("")
    add("### Step 3: rebuild the key")
    add("")
    add("With two shards, each shard's weight is the other shard's `X` divided by the sum of both `X`:")
    add("")
    add("- `W1 = X3 / (X1 + X3)` = `%s`" % h32(w[0]))
    add("- `W3 = X1 / (X1 + X3)` = `%s`" % h32(w[1]))
    add("")
    add("Then each number of the key data is `Y1 * W1 + Y3 * W3`. The first one:")
    add("")
    add("- `%s * %s` = `%s`" % (h32(used[0]["Y"][0]), h32(w[0]), h32(steps.field_multiply(used[0]["Y"][0], w[0]))))
    add("- `%s * %s` = `%s`" % (h32(used[1]["Y"][0]), h32(w[1]), h32(steps.field_multiply(used[1]["Y"][0], w[1]))))
    add("- XOR of the two = `%s`, written last byte first: `%s`" % (h32(a0), hexs(kd_first)))
    add("")
    add("Doing that for all %d numbers, cutting to %d bytes and dropping the 7-byte label gives" % (len(used[0]["Y"]), used[0]["L"]))
    add("")
    add("`KEY_D` = `%s`" % hexs(key_d))
    add("")
    add("the same key the app drew in \"Encryption\", step 1. Shards 1 and 2, and shards 2 and 3, give the same key (checked by the script).")
    add("")
    add("### Step 4: decrypt")
    add("")
    add("ChaCha20-Poly1305 with `KEY_D`, `NONCE_D`, and the extra data `00 %02x 6b` followed by `PUB`, on `CIPHER_D`:" % main_doc["N"])
    add("")
    add("`%s` = **`%s`**" % (hexs(recovered), recovered.decode()))
    add("")
    add("## The break-glass set (the fourth, trusted person)")
    add("")
    add("One ordinary shard can never open a secret that needs two. So the break-glass holder does not get a")
    add("fourth shard of the set above. They get a **separate backup of the same secret that needs 1 shard and has 1 shard**:")
    add("`break_glass_main_document.pdf` and `break_glass_key_shard.pdf`. It has its own keys:")
    add("")
    add("| | Normal set | Break-glass set |")
    add("|---|---|---|")
    add("| Backup name | `%s` | `%s` |" % (normal["document_id"], glass["document_id"]))
    add("| Shards needed | %d | %d |" % (main_doc["N"], glass_doc["N"]))
    add("| `PUB` | `%s...` | `%s...` |" % (hexs(main_doc["PUB"])[:16], hexs(glass_doc["PUB"])[:16]))
    add("")
    add("With 1 shard needed, the \"line\" is flat: the shard's `Y` numbers *are* the key data, and Step 3 has nothing to combine.")
    add("The script recovered `%s` from the break-glass pages alone." % glass_secret.decode())
    add("")
    add("Whoever holds both break-glass pages holds the secret. Keep them sealed, and consider cutting the codewords off")
    add("the key shard for a second person, so that even break-glass takes two people.")
    add("")
    add("## Check it yourself")
    add("")
    add("- **With the app:** open the live app or your own build, go to *Recover*, and scan the main document and")
    add("  any two key shards from a printout or from the PDFs on another screen, then type the codewords.")
    add("  (The pictures in `pages/` are small previews, too coarse to scan; use the PDFs.)")
    add("- **With the independent script** (needs Python with the `cryptography` package and the BIP-39 English word list):")
    add("  `python3 tools/check_printed_algorithm.py english.txt < examples/2-of-3/values.json`")
    add("- **From scratch:** follow the recovery steps printed on the last pages of any PDF here, using `values.json` for the QR texts.")
    add("")

    with open(os.path.join(folder, "README.md"), "w", encoding="utf-8") as handle:
        handle.write("\n".join(L))
    print("wrote README.md: normal set and break-glass set both recovered %r" % secret.decode())
    return 0


if __name__ == "__main__":
    sys.exit(main())
