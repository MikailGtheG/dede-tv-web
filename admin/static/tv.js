// Remote in the browser (page /tv): moving live picture, presses without
// reloading the page, keyboard. Without this script the page still works.
"use strict";
(function () {
  var form = document.getElementById("remote");
  var live = document.getElementById("live");
  var paused = document.getElementById("live-paused");
  var offline = document.getElementById("live-offline");
  if (!form || !live || !paused || !offline) return;
  var csrf = form.querySelector("input[name=csrf]").value;

  var IDLE_MS = 10 * 60 * 1000; // stop the picture when nobody uses the page
  var RETRY_MS = 2000;
  var STALL_MS = 10000;
  var REPEAT_MS = 120;
  var REPEATING = { up: 1, down: 1, left: 1, right: 1, "volume-up": 1, "volume-down": 1 };
  var KEYS = {
    ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
    Enter: "ok", Escape: "back", Backspace: "back",
    PageUp: "channel-up", PageDown: "channel-down",
    "+": "volume-up", "=": "volume-up", "-": "volume-down",
    m: "mute", M: "mute"
  };

  var running = false, timer = 0, failures = 0, lastUse = Date.now(), lastRepeat = 0;

  function show(element, on) { element.hidden = !on; }

  // Every frame is asked for once the last one arrived: a slow connection
  // simply gets fewer frames. The new picture replaces the old one only when
  // it is complete, so nothing flickers.
  function next(delay) {
    clearTimeout(timer);
    timer = setTimeout(load, delay);
  }

  function load() {
    if (!running) return;
    if (document.hidden) { running = false; return; }
    if (Date.now() - lastUse > IDLE_MS) { pause(); return; }
    var image = new Image();
    var done = false;
    var stall = setTimeout(function () { finish(false); image.src = ""; }, STALL_MS);
    function finish(ok) {
      if (done) return;
      done = true;
      clearTimeout(stall);
      if (!ok) { failed(); return; }
      image.id = live.id;
      image.alt = live.alt;
      image.width = live.width;
      image.height = live.height;
      live.replaceWith(image);
      live = image;
      failures = 0;
      show(offline, false);
      next(0);
    }
    image.onload = function () { finish(true); };
    image.onerror = function () { finish(false); };
    image.src = "/tv/frame.jpg?t=" + Date.now();
  }

  function failed() {
    failures += 1;
    if (failures > 1) show(offline, true);
    if (failures % 3 === 0) checkSession();
    next(RETRY_MS);
  }

  // A signed-out page gets redirected: show the sign-in instead of waiting.
  function checkSession() {
    fetch("/tv", { credentials: "same-origin", redirect: "manual" }).then(function (reply) {
      if (reply.type === "opaqueredirect") location.reload();
    }, function () {});
  }

  function start() {
    lastUse = Date.now();
    show(paused, false);
    if (!running) { running = true; next(0); }
  }

  function pause() {
    running = false;
    clearTimeout(timer);
    show(paused, true);
  }

  function send(action) {
    lastUse = Date.now();
    var body = new URLSearchParams();
    body.set("csrf", csrf);
    body.set("action", action);
    body.set("js", "1");
    fetch("/tv/key", { method: "POST", body: body, credentials: "same-origin" }).then(function (reply) {
      if (reply.redirected) { location.reload(); return; }
      show(offline, !reply.ok);
    }, function () { show(offline, true); });
  }

  function flash(action) {
    var button = form.querySelector('button[value="' + action + '"]');
    if (!button) return;
    button.classList.add("hit");
    setTimeout(function () { button.classList.remove("hit"); }, 150);
  }

  form.addEventListener("click", function (event) {
    var button = event.target.closest("button[name=action]");
    if (!button) return;
    event.preventDefault();
    send(button.value);
  });

  document.addEventListener("keydown", function (event) {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    var action = KEYS[event.key] || (/^[0-9]$/.test(event.key) ? "digit-" + event.key : null);
    if (!action) return;
    // Enter on a focused button or link is that button's own click.
    if (event.key === "Enter" && event.target.closest("a, button")) return;
    event.preventDefault();
    if (event.repeat) {
      if (!REPEATING[action] || Date.now() - lastRepeat < REPEAT_MS) return;
      lastRepeat = Date.now();
    }
    flash(action);
    send(action);
  });

  paused.addEventListener("click", start);
  document.addEventListener("visibilitychange", function () {
    if (!document.hidden && paused.hidden) start();
  });
  start();
})();
