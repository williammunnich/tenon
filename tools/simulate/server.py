#!/usr/bin/env python3
# server.py: the test server for tenon's device simulations.
#
# Project: tenon (fork of paperback).
#
# What it does:
#   - serves the built app (dist/) like the real website does;
#   - when the address has "?sim=...", adds one extra script (driver.js) to the
#     page, which then operates the real app like a person would;
#   - is "the air" between simulated devices: one browser posts a picture of a
#     QR code, another browser fetches it and gives it to the app's scanner;
#   - is "the printer and the eyes": it turns a PDF the app produced into a
#     picture of its first page (pdftoppm) and reads the codewords printed on
#     a key shard (pdftotext), the way a person would read them off paper;
#   - collects the results each browser reports.
#
# It is only for tests. It is never part of the published app.
#
# @usage  python3 tools/simulate/server.py DIST_FOLDER WORK_FOLDER [PORT]
#         (normally started by run.py)
# Needs pdftoppm and pdftotext (brew install poppler).
#
# @author Claude (Anthropic), written for and prompted by William Munnich
# @date Last edited 2026-12-21

import http.server
import json
import os
import re
import subprocess
import sys
import urllib.parse

DIST = os.path.abspath(sys.argv[1])
WORK = os.path.abspath(sys.argv[2])
PORT = int(sys.argv[3]) if len(sys.argv) > 3 else 8388
HERE = os.path.dirname(os.path.abspath(__file__))
DRIVER_TAG = b'<script type="module" src="/_sim/driver.js"></script>'


def safe_name(text):
    """Keeps a path piece harmless.

    @param text: a name from a URL
    @return: the name with everything but letters, digits, dot, dash and underscore removed
    """
    return re.sub(r"[^A-Za-z0-9._-]", "", text)


def codewords_of(pdf_path):
    """Reads the 24 codewords printed on page 1 of a key shard PDF.

    @param pdf_path: path of the key shard PDF
    @return: the words separated by spaces, in printed order
    """
    text = subprocess.run(["pdftotext", "-layout", "-f", "1", "-l", "1", pdf_path, "-"],
                          capture_output=True, text=True, check=True).stdout
    after = text[text.index("Codewords"):]
    words = []
    for line in after.splitlines()[1:]:
        # The codeword lines are indented; "Shard", "Document" and the ids sit at the left edge.
        # Words may be two spaces apart when the page text is laid out, so any
        # run of lower-case words and spaces after the indent is taken.
        match = re.search(r" {10,}([a-z][a-z ]*)$", line)
        if match:
            words.extend(match.group(1).split())
    return " ".join(words[:24])


class Handler(http.server.SimpleHTTPRequestHandler):
    """Serves the app and the /_sim/ helper addresses described at the top."""

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=DIST, **kwargs)

    def log_message(self, *args):
        """Keeps the console quiet."""

    def send_bytes(self, status, body, kind="application/octet-stream"):
        """Sends one complete answer.

        @param status: HTTP status number
        @param body: the bytes to send
        @param kind: the content type
        """
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def stored_path(self, parts):
        """@param parts: [run, name] from the URL
        @return: where that item is kept on disk"""
        folder = os.path.join(WORK, safe_name(parts[0]))
        os.makedirs(folder, exist_ok=True)
        return os.path.join(folder, safe_name(parts[1]))

    def do_GET(self):
        """Answers page loads and the helper addresses."""
        url = urllib.parse.urlparse(self.path)
        query = urllib.parse.parse_qs(url.query)
        parts = url.path.strip("/").split("/")

        if url.path in ("/", "/index.html") and "sim" in query:
            with open(os.path.join(DIST, "index.html"), "rb") as handle:
                page = handle.read().replace(b"</body>", DRIVER_TAG + b"</body>")
            return self.send_bytes(200, page, "text/html")
        if url.path == "/_sim/driver.js":
            with open(os.path.join(HERE, "driver.js"), "rb") as handle:
                return self.send_bytes(200, handle.read(), "text/javascript")
        # The simulations run without the offline copy, so that every load gets
        # the page with the driver. Offline behaviour is tested separately (offline.mjs).
        if url.path == "/sw.js" and os.environ.get("TENON_SIM_NO_SW") == "1":
            return self.send_bytes(404, b"")
        if parts[0] == "_sim" and len(parts) == 4:
            action, path = parts[1], self.stored_path(parts[2:])
            if not os.path.exists(path):
                return self.send_bytes(404, b"")
            if action == "get":
                with open(path, "rb") as handle:
                    return self.send_bytes(200, handle.read())
            if action == "page":
                dpi = safe_name(query.get("dpi", ["200"])[0])
                out = path + "-" + dpi
                subprocess.run(["pdftoppm", "-r", dpi, "-gray", "-png", "-f", "1", "-l", "1",
                                "-singlefile", path, out], check=True)
                with open(out + ".png", "rb") as handle:
                    return self.send_bytes(200, handle.read(), "image/png")
            if action == "words":
                return self.send_bytes(200, codewords_of(path).encode(), "text/plain")
        return super().do_GET()

    def do_POST(self):
        """Stores an item (put) or a line of results (report)."""
        parts = self.path.strip("/").split("/")
        body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
        if parts[0] == "_sim" and len(parts) == 4 and parts[1] == "put":
            with open(self.stored_path(parts[2:]), "wb") as handle:
                handle.write(body)
            return self.send_bytes(204, b"")
        if parts[0] == "_sim" and len(parts) == 3 and parts[1] == "report":
            with open(os.path.join(WORK, "results.jsonl"), "ab") as handle:
                handle.write(json.dumps(json.loads(body)).encode() + b"\n")
            return self.send_bytes(204, b"")
        return self.send_bytes(404, b"")


if __name__ == "__main__":
    os.makedirs(WORK, exist_ok=True)
    http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
