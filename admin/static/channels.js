// Channel page: drop films or a whole folder, upload them one by one with
// progress, then send them to the TV once. Without this script the form
// uploads the chosen files in one go.
"use strict";
(function () {
  var form = document.getElementById("upload");
  var send = document.getElementById("send");
  if (!form || !send || !window.FormData || !window.XMLHttpRequest) return;
  var picker = form.querySelector("input[name=film]");
  var folder = form.querySelector(".folder");
  var drop = form.querySelector(".drop");
  var queue = form.querySelector(".queue");
  var button = form.querySelector("button[type=submit]");
  var csrf = form.querySelector("input[name=csrf]").value;
  var text = form.dataset;
  var VIDEO = /\.(mp4|mkv|mov|m4v|webm|avi|ts)$/i;
  var REASONS = { exists: text.exists, "bad-name": text.badName, "needs-install": text.needsInstall };
  var entries = [];
  var busy = false;

  folder.hidden = false;
  picker.required = false;
  form.classList.add("enhanced");

  function add(files) {
    for (var i = 0; i < files.length; i++) {
      var file = files[i];
      var item = document.createElement("li");
      var name = document.createElement("span");
      var bar = document.createElement("progress");
      var state = document.createElement("span");
      name.className = "name";
      name.textContent = file.name;
      state.className = "state";
      bar.max = 100;
      bar.value = 0;
      item.append(name, bar, state);
      queue.append(item);
      var entry = { file: file, item: item, bar: bar, state: state, status: "waiting" };
      if (VIDEO.test(file.name)) {
        state.textContent = text.waiting;
      } else {
        entry.status = "skipped";
        item.className = "skipped";
        state.textContent = text.skipped;
      }
      entries.push(entry);
    }
    queue.hidden = entries.length === 0;
  }

  // A dropped folder arrives as an entry tree.
  function walk(entry, done) {
    if (entry.isFile) {
      entry.file(function (file) { done([file]); }, function () { done([]); });
      return;
    }
    var reader = entry.createReader();
    var found = [];
    (function more() {
      reader.readEntries(function (batch) {
        if (!batch.length) {
          var pending = found.length;
          var files = [];
          if (!pending) { done(files); return; }
          found.forEach(function (child) {
            walk(child, function (list) {
              files = files.concat(list);
              if (--pending === 0) done(files);
            });
          });
          return;
        }
        found = found.concat(Array.prototype.slice.call(batch));
        more();
      }, function () { done([]); });
    })();
  }

  picker.addEventListener("change", function () { add(picker.files); picker.value = ""; });
  folder.querySelector("input").addEventListener("change", function (event) {
    add(event.target.files);
    event.target.value = "";
  });
  drop.addEventListener("dragover", function (event) {
    event.preventDefault();
    drop.classList.add("over");
  });
  drop.addEventListener("dragleave", function () { drop.classList.remove("over"); });
  drop.addEventListener("drop", function (event) {
    event.preventDefault();
    drop.classList.remove("over");
    var items = event.dataTransfer.items;
    if (!items || !items.length || !items[0].webkitGetAsEntry) {
      add(event.dataTransfer.files);
      return;
    }
    Array.prototype.forEach.call(items, function (item) {
      var entry = item.webkitGetAsEntry();
      if (entry) walk(entry, add);
    });
  });

  function upload(entry, done) {
    var body = new FormData();
    body.append("csrf", csrf); // must come before the file
    body.append("film", entry.file, entry.file.name);
    var request = new XMLHttpRequest();
    request.open("POST", form.action + "?defer=1");
    entry.status = "sending";
    request.upload.onprogress = function (event) {
      if (event.lengthComputable) entry.bar.value = Math.round(100 * event.loaded / event.total);
    };
    request.onload = function () {
      if (request.status === 204) {
        entry.status = "done";
        entry.bar.value = 100;
        entry.item.className = "done";
        entry.state.textContent = text.ok;
      } else {
        fail(entry, REASONS[request.responseText] || text.failed);
      }
      done();
    };
    request.onerror = function () { fail(entry, text.failed); done(); };
    request.send(body);
  }

  function fail(entry, reason) {
    entry.status = "failed";
    entry.item.className = "failed";
    entry.state.textContent = reason;
  }

  function next() {
    var entry = entries.find(function (e) { return e.status === "waiting"; });
    if (entry) { upload(entry, next); return; }
    busy = false;
    button.disabled = false;
    var ok = entries.some(function (e) { return e.status === "done"; });
    var failed = entries.some(function (e) { return e.status === "failed"; });
    if (ok && !failed) {
      var note = document.createElement("p");
      note.className = "msg ok";
      note.setAttribute("role", "status");
      note.textContent = text.done;
      queue.after(note);
      send.submit();
    }
  }

  form.addEventListener("submit", function (event) {
    event.preventDefault();
    if (busy) return;
    if (picker.files.length) add(picker.files);
    busy = true;
    button.disabled = true;
    next();
  });

  window.addEventListener("beforeunload", function (event) {
    if (busy) event.preventDefault();
  });
})();
