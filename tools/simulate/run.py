#!/usr/bin/env python3
# run.py: runs tenon's device simulations and prints what passed and failed.
#
# Project: tenon (fork of paperback).
#
# What a simulation is: a real browser opens the real built app (dist/) from a
# local test server, and a script (driver.js) operates it like a person. A
# "meeting" uses three browsers as three devices: one splits a secret, one
# receives a key shard from the first one's screen, one recovers the secret
# from pictures of the printed pages. Other runs try mistakes and accidents
# (see driver.js for the list).
#
# The browsers used are the ones installed on this Mac:
#   chrome   Google Chrome, headless, with a phone-sized or laptop-sized window
#            and a phone's name ("user agent"). Engine: Blink, as on Android.
#   firefox  Firefox, headless, with a throwaway profile. Engine: Gecko.
#   safari   Safari, in a background tab of the normal Safari (it has no
#            headless mode). Engine: WebKit, the engine every iPhone browser uses.
# Limits, stated plainly: these are desktop browsers. There is no real phone,
# no touch screen and no real camera. Chrome's pretend camera plays a film of
# a printed page; that is the nearest thing to pointing a phone at paper.
#
# @usage  python3 tools/simulate/run.py [--only WORD] [--out FILE.md]
#         (normally: ./build.sh simulate)
# @param  --only WORD  run only the steps whose name contains WORD
# @param  --out FILE   also write the report as Markdown to FILE
# @exit   0 if every check passed, 1 otherwise
#
# Needs: Google Chrome, Firefox, Safari, pdftoppm and pdftotext (poppler).
#
# @author Claude (Anthropic), written for and prompted by William Munnich
# @date Last edited 2026-12-21

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
PORT = 8388
BASE = "http://localhost:%d/" % PORT
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
FIREFOX = "/Applications/Firefox.app/Contents/MacOS/firefox"

# Names that browsers on phones give themselves. Only the name and the window
# size are imitated; the engine stays desktop Chrome's.
ANDROID_AGENT = ("Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) "
                 "Chrome/140.0.0.0 Mobile Safari/537.36")

# Firefox settings for a quiet throwaway profile with a pretend camera.
FIREFOX_PREFS = """
user_pref("media.navigator.streams.fake", true);
user_pref("media.navigator.permission.disabled", true);
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("browser.aboutwelcome.enabled", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("toolkit.telemetry.reportingpolicy.firstRun", false);
user_pref("app.update.enabled", false);
"""


def start_browser(kind, url, work, film=None):
    """Opens a browser on an address.

    @param kind: "chrome-phone", "chrome-laptop", "firefox" or "safari"
    @param url: the address to open
    @param work: folder for throwaway profiles
    @param film: for chrome, a .y4m film the pretend camera plays, or None
    @return: a function that closes the browser again
    """
    profile = tempfile.mkdtemp(prefix=kind + "-", dir=work)
    if kind.startswith("chrome"):
        size = "412,915" if kind == "chrome-phone" else "1280,900"
        command = [CHROME, "--headless=new", "--user-data-dir=" + profile, "--no-first-run",
                   "--no-default-browser-check", "--disable-extensions", "--window-size=" + size,
                   "--use-fake-ui-for-media-stream", "--use-fake-device-for-media-stream"]
        if kind == "chrome-phone":
            command.append("--user-agent=" + ANDROID_AGENT)
        if film:
            command.append("--use-file-for-fake-video-capture=" + film)
        process = subprocess.Popen(command + [url], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif kind == "firefox":
        with open(os.path.join(profile, "user.js"), "w") as handle:
            handle.write(FIREFOX_PREFS)
        process = subprocess.Popen([FIREFOX, "--headless", "--no-remote", "--profile", profile, url],
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif kind == "safari":
        # -g: do not bring Safari to the front.
        subprocess.run(["open", "-g", "-a", "Safari", url], check=True)
        process = None
    else:
        raise ValueError(kind)

    def close():
        if process:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
        else:
            # Close only the tabs this test opened (their address has our port).
            script = ('tell application "Safari" to close (every tab of every window '
                      'whose URL contains "localhost:%d")' % PORT)
            subprocess.run(["osascript", "-e", script], capture_output=True)
        shutil.rmtree(profile, ignore_errors=True)
    return close


def reports(work):
    """@param work: the work folder
    @return: every report received so far, as a list of dicts"""
    path = os.path.join(work, "results.jsonl")
    if not os.path.exists(path):
        return []
    with open(path) as handle:
        return [json.loads(line) for line in handle if line.strip()]


def play(work, kind, sim, run, extra="", film=None, timeout=300):
    """Runs one simulation in one browser and waits for its report.

    @param work: the work folder
    @param kind: which browser (see start_browser)
    @param sim: the driver's "sim" value
    @param run: the meeting's name
    @param extra: more address parameters, starting with "&"
    @param film: a film for Chrome's pretend camera, or None
    @param timeout: seconds to wait for the report
    @return: the report dict, or a made-up failing one if none arrived
    """
    url = "%s?sim=%s&run=%s&dev=%s%s" % (BASE, sim, run, kind, extra)
    close = start_browser(kind, url, work, film)
    try:
        deadline = time.time() + timeout
        while time.time() < deadline:
            for report in reports(work):
                if (report["run"], report["sim"], report["dev"]) == (run, sim, kind):
                    return report
            time.sleep(1)
        return {"run": run, "sim": sim, "dev": kind, "results": [
            {"name": "the browser finished and reported", "ok": False,
             "note": "no report within %d seconds" % timeout}]}
    finally:
        close()


def make_film(pdf, out, dpi):
    """Makes a film for Chrome's pretend camera: the top of a PDF page, still,
    as 1280x720 grey frames in the simple "y4m" format.

    @param pdf: the PDF whose first page is filmed
    @param out: path of the .y4m file to write
    @param dpi: how finely the page is rendered (a stand-in for camera distance)
    """
    base = out + "-page"
    subprocess.run(["pdftoppm", "-r", str(dpi), "-gray", "-f", "1", "-l", "1", "-singlefile", pdf, base], check=True)
    with open(base + ".pgm", "rb") as handle:
        assert handle.readline().strip() == b"P5"
        width, height = [int(n) for n in handle.readline().split()]
        handle.readline()
        pixels = handle.read()
    frame_w, frame_h = 1280, 720
    luma = bytearray(b"\xff" * (frame_w * frame_h))
    left = max(0, (frame_w - width) // 2)
    for row in range(min(frame_h, height)):
        line = pixels[row * width: row * width + min(width, frame_w)]
        luma[row * frame_w + left: row * frame_w + left + len(line)] = line
    chroma = b"\x80" * (frame_w * frame_h // 2)
    with open(out, "wb") as handle:
        handle.write(b"YUV4MPEG2 W%d H%d F10:1 Ip A1:1 C420jpeg\n" % (frame_w, frame_h))
        for _ in range(20):
            handle.write(b"FRAME\n" + bytes(luma) + chroma)


def main():
    """Runs every simulation, prints the report, optionally writes it to a file.

    @return: process exit status
    """
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
    out = sys.argv[sys.argv.index("--out") + 1] if "--out" in sys.argv else ""
    work = tempfile.mkdtemp(prefix="tenon-sim-")
    environment = dict(os.environ, TENON_SIM_NO_SW="1")
    server = subprocess.Popen([sys.executable, os.path.join(HERE, "server.py"),
                               os.path.join(REPO, "dist"), work, str(PORT)], env=environment)
    time.sleep(1)
    sections = []

    def wanted(name):
        return only in name

    try:
        # Meetings: who splits, who receives a shard, who recovers.
        meetings = [
            ("unlike-1", "chrome-phone", "firefox", "safari"),
            ("unlike-2", "safari", "chrome-phone", "firefox"),
            ("unlike-3", "firefox", "safari", "chrome-laptop"),
            ("like-chrome", "chrome-phone", "chrome-phone", "chrome-phone"),
            ("like-firefox", "firefox", "firefox", "firefox"),
            ("like-safari", "safari", "safari", "safari"),
        ]
        for name, splits, receives, recovers in meetings:
            if not wanted("meeting-" + name):
                continue
            title = "Meeting %s: %s splits, %s receives a shard, %s recovers" % (name, splits, receives, recovers)
            print(title, flush=True)
            parts = [play(work, splits, "dealer", name), play(work, receives, "holder", name),
                     play(work, recovers, "recoverer", name)]
            sections.append((title, parts))

        for kind in ("chrome-phone", "firefox", "safari"):
            for sim, label in (("failures", "Mistakes, misunderstandings and accidents"),
                               ("pictures", "Poor pictures of a key shard code"),
                               ("reload", "Accidental reload")):
                if not wanted(sim + "-" + kind):
                    continue
                title = "%s, on %s" % (label, kind)
                print(title, flush=True)
                sections.append((title, [play(work, kind, sim, sim + "-" + kind, timeout=600)]))

        if wanted("camera"):
            print("Live camera", flush=True)
            pdfs = os.path.join(work, "camera-setup")
            play(work, "chrome-laptop", "dealer", "camera-setup")
            parts = []
            for page, expect, dpi in (("main.pdf", "main", 100), ("shard1.pdf", "shard", 150)):
                film = os.path.join(work, expect + ".y4m")
                make_film(os.path.join(pdfs, page), film, dpi)
                report = play(work, "chrome-phone", "camera", "camera-" + expect, "&expect=" + expect, film)
                report["dev"] = "chrome-phone, pretend camera filming the %s page" % expect
                parts.append(report)
            report = play(work, "firefox", "camera", "camera-firefox")
            report["dev"] = "firefox, pretend camera showing a test pattern"
            parts.append(report)
            sections.append(("Live camera (pretend cameras)", parts))
    finally:
        server.terminate()

    lines, total, failed = [], 0, 0
    for title, parts in sections:
        lines.append("\n### " + title + "\n")
        lines.append("| Device | Check | Result | What was seen |")
        lines.append("|---|---|---|---|")
        for report in parts:
            for result in report["results"]:
                total += 1
                failed += 0 if result["ok"] else 1
                note = result["note"].replace("|", "/").replace("\n", " ")
                lines.append("| %s | %s | %s | %s |" % (report["dev"], result["name"].replace("|", "/"),
                                                      "ok" if result["ok"] else "**PROBLEM**", note))
    summary = "%d checks, %d ok, %d problems" % (total, total - failed, failed)
    text = summary + "\n" + "\n".join(lines) + "\n"
    print("\n" + summary)
    for title, parts in sections:
        for report in parts:
            for result in report["results"]:
                if not result["ok"]:
                    print("PROBLEM [%s] %s: %s" % (report["dev"], result["name"], result["note"][:200]))
    if out:
        with open(out, "w") as handle:
            handle.write(text)
    shutil.rmtree(work, ignore_errors=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
