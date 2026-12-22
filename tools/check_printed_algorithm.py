#!/usr/bin/env python3
# check_printed_algorithm.py: proves that the recovery steps printed on every
# tenon PDF (pkg/tenon-web/src/recovery_sheet.txt) really recover a secret.
#
# Project: tenon (fork of paperback).
#
# How: this script is a second, independent implementation of recovery. It
# shares no code with paperback or tenon. It follows the printed sheet step by
# step (the function names below are the sheet's own headings) and is given
# only what a person would read off the paper: the QR texts and the codewords.
# If its result equals the original secret, the printed description is
# complete and correct. If you change recovery_sheet.txt, change this file to
# match and run it again.
#
# @usage  ./build.sh check-paper          (runs this against fresh backups)
#         python3 tools/check_printed_algorithm.py WORDLIST < vectors.json
# @param  WORDLIST  path to the BIP-39 English word list (2048 lines)
# @stdin  one or more lines of JSON from the dump_vectors example
# @exit   0 if every backup was recovered exactly, 1 otherwise
#
# Needs the Python package "cryptography" for the three standard building
# blocks the sheet names as standards: ChaCha20-Poly1305, Ed25519, and
# (through hashlib) BLAKE2b. Everything else is written out here.
#
# @author Claude (Anthropic), written for and prompted by William Munnich
# @date Last edited 2026-12-21

import hashlib
import itertools
import json
import sys

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305


def base10(text):
    """Sheet: BASE10. Turns a QR text into bytes.

    @param text: the text of a QR code ("9" then decimal digits)
    @return: the bytes
    @raise ValueError: if the text does not start with "9"
    """
    if not text.startswith("9"):
        raise ValueError("not a BASE10 text")
    digits = text[1:]
    zeros = len(digits) - len(digits.lstrip("0"))
    rest = digits[zeros:]
    number = int(rest) if rest else 0
    body = number.to_bytes((number.bit_length() + 7) // 8, "big")
    return bytes(zeros) + body


class Reader:
    """Reads fields off the front of a byte string, in order."""

    def __init__(self, data):
        """@param data: the bytes to read from"""
        self.data = data
        self.position = 0

    def take(self, count):
        """Takes the next `count` bytes.

        @param count: how many bytes
        @return: those bytes
        @raise ValueError: if fewer are left
        """
        piece = self.data[self.position:self.position + count]
        if len(piece) != count:
            raise ValueError("data is cut short")
        self.position += count
        return piece

    def varint(self):
        """Sheet: VARINT. Reads one whole number.

        @return: the number
        """
        number, shift = 0, 0
        while True:
            byte = self.take(1)[0]
            number |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return number

    def expect_varint(self, value):
        """Reads a VARINT and insists on its value.

        @param value: the number that must be there
        @raise ValueError: if a different number is there
        """
        found = self.varint()
        if found != value:
            raise ValueError("expected marker %x, found %x" % (value, found))

    def expect_bytes(self, value):
        """Reads fixed bytes and insists on their value.

        @param value: the bytes that must be there
        @raise ValueError: if different bytes are there
        """
        if self.take(len(value)) != value:
            raise ValueError("expected bytes %s" % value.hex())

    def rest(self):
        """@return: every byte not yet read"""
        return self.take(len(self.data) - self.position)


def step1_read_main_document(qr_texts):
    """Sheet: STEP 1. Joins the main document's codes and splits its fields.

    @param qr_texts: the texts of the "document data" QR codes, in any order
    @return: dict with DOC, N, NONCE_D, CIPHER_D, PUB, SIG_D
    """
    pieces = {}
    for text in qr_texts:
        reader = Reader(base10(text))
        reader.expect_bytes(b"Pb")
        reader.expect_varint(0)
        reader.expect_bytes(b"D")
        count = reader.varint()
        index = reader.varint()
        pieces[index] = reader.rest()
    doc = b"".join(pieces[index] for index in range(count))

    reader = Reader(doc)
    reader.expect_varint(0)
    n = reader.varint()
    reader.expect_varint(0xFECACA201305)
    nonce = reader.take(12)
    reader.expect_varint(0xFCCACA201305)
    cipher = reader.take(reader.varint())
    reader.expect_bytes(b"\xed\x01")
    pub = reader.take(32)
    reader.expect_bytes(b"\xef\x01")
    sig = reader.take(64)
    if reader.rest():
        raise ValueError("extra bytes after the main document")
    return {"DOC": doc, "N": n, "NONCE_D": nonce, "CIPHER_D": cipher, "PUB": pub, "SIG_D": sig}


def step2_open_key_shard(qr_text, codewords, wordlist):
    """Sheet: STEP 2. Decrypts one key shard with its codewords.

    @param qr_text: the text of the shard's QR code
    @param codewords: the 24 words, separated by spaces
    @param wordlist: the 2048 BIP-39 English words, in order
    @return: dict with PLAIN_S, CHECK, X, Y (list), threshold, L, PUB, SIG_S
    """
    # a.
    reader = Reader(base10(qr_text))
    reader.expect_varint(0xFECACA201305)
    nonce = reader.take(12)
    reader.expect_varint(0xFCCACA201305)
    cipher = reader.take(reader.varint())

    # b.
    bits = "".join(format(wordlist.index(word), "011b") for word in codewords.split())
    if len(bits) != 264:
        raise ValueError("there must be 24 codewords")
    key = int(bits[:256], 2).to_bytes(32, "big")
    if int(bits[256:], 2) != hashlib.sha256(key).digest()[0]:
        raise ValueError("codeword check failed")

    # c.
    plain = ChaCha20Poly1305(key).decrypt(nonce, cipher, None)

    # d.
    reader = Reader(plain)
    reader.expect_varint(0)
    check = reader.take(36)
    x = reader.varint()
    ys = [reader.varint() for _ in range(reader.varint())]
    threshold = reader.varint()
    length = reader.varint()
    reader.expect_bytes(b"\xed\x01")
    pub = reader.take(32)
    reader.expect_bytes(b"\xef\x01")
    sig = reader.take(64)
    return {"PLAIN_S": plain, "CHECK": check, "X": x, "Y": ys, "threshold": threshold,
            "L": length, "PUB": pub, "SIG_S": sig}


def field_multiply(a, b):
    """Sheet: STEP 3, "a * b" in GF(2^32).

    @param a: a 32-bit number
    @param b: a 32-bit number
    @return: their product in the field
    """
    p = 0
    for _ in range(32):
        if b & 1:
            p ^= a
        t = (a >> 31) & 1
        a = (a << 1) & 0xFFFFFFFF
        if t:
            a ^= 0x00400007
        b >>= 1
    return p


def field_inverse(a):
    """Sheet: STEP 3, "1 / a": a to the power 2^32 - 2, by repeated squaring.

    @param a: a non-zero 32-bit number
    @return: the number that multiplies with `a` to give 1
    """
    result, power, exponent = 1, a, 2**32 - 2
    while exponent:
        if exponent & 1:
            result = field_multiply(result, power)
        power = field_multiply(power, power)
        exponent >>= 1
    return result


def step3_rebuild_shared_key_data(shards):
    """Sheet: STEP 3. Shamir recovery of KD, then KEY_D out of it.

    @param shards: N opened shards (results of step2_open_key_shard)
    @return: KEY_D, 32 bytes
    """
    weights = []
    for i, shard in enumerate(shards):
        w = 1
        for k, other in enumerate(shards):
            if k != i:
                w = field_multiply(w, field_multiply(other["X"], field_inverse(other["X"] ^ shard["X"])))
        weights.append(w)

    kd = b""
    for j in range(len(shards[0]["Y"])):
        s = 0
        for shard, w in zip(shards, weights):
            s ^= field_multiply(shard["Y"][j], w)
        kd += s.to_bytes(4, "little")
    kd = kd[:shards[0]["L"]]

    reader = Reader(kd)
    reader.expect_varint(0xFFCACA201305)
    return reader.take(32)


def step4_decrypt(main, key_d):
    """Sheet: STEP 4. Decrypts the secret.

    @param main: the result of step1_read_main_document
    @param key_d: KEY_D from step 3
    @return: the secret bytes
    """
    n = main["N"]
    if n >= 128:
        raise ValueError("this checker only writes VARINT N for N below 128")
    ad = bytes([0, n, 0x6B]) + main["PUB"]
    return ChaCha20Poly1305(key_d).decrypt(main["NONCE_D"], main["CIPHER_D"], ad)


def optional_checks(main, shards):
    """Sheet: OPTIONAL CHECKS. Raises if any check fails.

    @param main: the result of step1_read_main_document
    @param shards: the opened shards used for recovery
    @raise Exception: on the first failed check
    """
    check = bytes([0xA0, 0xE4, 0x02, 0x20]) + hashlib.blake2b(main["DOC"], digest_size=32).digest()
    public = Ed25519PublicKey.from_public_bytes(main["PUB"])
    public.verify(main["SIG_D"], main["DOC"][:-66])
    for shard in shards:
        assert shard["PUB"] == main["PUB"], "PUB differs"
        assert shard["CHECK"] == check, "CHECK differs"
        assert shard["threshold"] == main["N"], "threshold differs"
        public.verify(shard["SIG_S"], shard["PLAIN_S"][:-66])
    assert len({shard["X"] for shard in shards}) == len(shards), "two shards share an X"


def main():
    """Recovers every backup given on standard input, with every possible
    choice of N shards, and compares each result with the original secret.

    @return: process exit status (0 = all recovered exactly)
    """
    with open(sys.argv[1], encoding="utf-8") as handle:
        wordlist = handle.read().split()
    assert len(wordlist) == 2048, "the word list must have 2048 words"

    failures = 0
    for line in sys.stdin:
        # paperback's PDF code prints a debug copy of the main document first;
        # only the lines that are JSON objects are test vectors.
        if not line.startswith("{"):
            continue
        vector = json.loads(line)
        secret = bytes.fromhex(vector["secret_hex"])
        # Reversed, to prove the order of scanning does not matter.
        main_document = step1_read_main_document(list(reversed(vector["main"])))
        opened = [step2_open_key_shard(s["qr"], s["codewords"], wordlist) for s in vector["shards"]]
        groups = list(itertools.combinations(opened, main_document["N"]))
        for group in groups:
            optional_checks(main_document, group)
            recovered = step4_decrypt(main_document, step3_rebuild_shared_key_data(list(group)))
            if recovered != secret:
                failures += 1
        print("%d-of-%d, secret of %d bytes, %d main code(s): %d shard combination(s) %s" % (
            main_document["N"], len(opened), len(secret), len(vector["main"]), len(groups),
            "FAILED" if failures else "recovered exactly"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
