#!/usr/bin/env python3
"""Submit the console's forms from a real browser (Chromium, DevTools).

Scripted HTTP clients set the Origin header themselves; only a browser shows
whether its own headers pass same_origin(). Usage: browser-forms.py BINARY
"""
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request

import websocket  # python3-websocket

PORT = int(os.environ.get("DEDE_BROWSER_TEST_PORT", "18097"))
URL = f"http://127.0.0.1:{PORT}"


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Browser:
    def __init__(self, browser, profile):
        port = free_port()
        self.process = subprocess.Popen(
            [browser, "--headless=new", "--no-sandbox", "--disable-gpu", f"--user-data-dir={profile}",
             f"--remote-debugging-port={port}", "about:blank"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            try:
                pages = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json"))
                target = next(p for p in pages if p["type"] == "page")
                break
            except (OSError, StopIteration):
                time.sleep(0.2)
        else:
            raise SystemExit("browser did not start")
        self.ws = websocket.create_connection(target["webSocketDebuggerUrl"], suppress_origin=True)
        self.next_id = 0

    def call(self, method, **params):
        self.next_id += 1
        self.ws.send(json.dumps({"id": self.next_id, "method": method, "params": params}))
        while True:
            message = json.loads(self.ws.recv())
            if message.get("id") == self.next_id:
                return message.get("result", {})

    def js(self, expression):
        result = self.call("Runtime.evaluate", expression=expression, returnByValue=True)
        return result.get("result", {}).get("value")

    def open(self, url):
        self.call("Page.navigate", url=url)
        self.settle()

    def settle(self):
        time.sleep(0.5)
        for _ in range(50):
            if self.js("document.readyState") == "complete":
                return
            time.sleep(0.2)

    def submit(self, fields, form="form"):
        """Fill the fields and press the form's button like a person would."""
        for name, value in fields.items():
            self.js(f"document.querySelector({form!r} + ' [name={name}]').value = {json.dumps(value)}")
        self.js(f"document.querySelector({form!r} + ' button[type=submit], ' + {form!r} + ' button').click()")
        self.settle()
        return self.js("document.body.innerText") or ""


def main(binary):
    work = tempfile.mkdtemp()
    for d in ("state", "run", "media"):
        os.mkdir(os.path.join(work, d))
    env = dict(os.environ, DEDE_ADMIN_LISTEN=f"127.0.0.1:{PORT}", DEDE_ADMIN_STATE=f"{work}/state",
               DEDE_ADMIN_RUNTIME=f"{work}/run", DEDE_UI_CONFIG=f"{work}/ui.conf",
               DEDE_CHANNELS_CONFIG=f"{work}/vc.conf", DEDE_MEDIA_ROOT=f"{work}/media")
    server = subprocess.Popen([binary], env=env)
    browser_path = next(p for p in ("/usr/bin/chromium", "/usr/bin/chromium-browser", "/usr/bin/google-chrome")
                        if os.path.exists(p))
    browser = None
    failures = []
    try:
        browser = Browser(browser_path, f"{work}/profile")
        for _ in range(50):
            if os.path.exists(f"{work}/run/setup-code"):
                break
            time.sleep(0.2)
        browser.open(f"{URL}/setup")
        code = open(f"{work}/run/setup-code").read().strip()
        page = browser.submit({"code": code, "password": "Mein Passwort!", "repeat": "Mein Passwort!"})
        if "Das Passwort ist gespeichert" not in page:
            failures.append(f"setup: {page[:200]!r}")
        # A signed-in form (CSRF field and Origin).
        browser.open(f"{URL}/language")
        page = browser.submit({}, form="form[action='/language']") if browser.js(
            "!!document.querySelector(\"form[action='/language']\")") else "no language form"
        if "abgelehnt" in page or "rejected" in page or "no language form" in page:
            failures.append(f"language: {page[:200]!r}")
        browser.open(f"{URL}/")
        page = browser.submit({}, form="form[action='/logout']")
        if "Passwort" not in page:
            failures.append(f"logout: {page[:200]!r}")
        browser.open(f"{URL}/login")
        page = browser.submit({"password": "Mein Passwort!"})
        if "abgelehnt" in page or "Abmelden" not in page:
            failures.append(f"login: {page[:200]!r}")
    finally:
        if browser:
            browser.process.kill()
        server.kill()
    for failure in failures:
        print(f"FAIL {failure}")
    print("browser forms: " + ("FAIL" if failures else "PASS"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
