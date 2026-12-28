// RANNA desktop/mobile bridge — no-op in a plain browser.
// In Tauri: syncs the schedule to the Rust engine (rings even if the
// window is hidden) and plays bell sequences emitted by the engine.
(function () {
  var T = window.__TAURI__;
  if (!T) { console.info("[RANNA] browser mode — engine bridge inactive"); return; }
  var invoke = T.core.invoke, listen = T.event.listen;

  function scheduleFromState() {
    try {
      var s = JSON.parse(localStorage.getItem("ranna-prototype-v1") || "{}");
      if (!s.templates) return null;
      return JSON.stringify({
        app: "RANNA", schemaVersion: 1, timezone: "Africa/Casablanca",
        activeTemplate: s.activeTemplate || "normal",
        schoolName: (s.school && s.school.name) || s.schoolName || "",
        langMode: s.langMode || "fr", announceGlobal: s.announceGlobal !== false,
        volume: s.volume == null ? 0.8 : s.volume,
        anthem: s.anthem || { enabled: true, monday: true, lastDay: true, occasions: true, version: "voix" },
        calendar: s.calendar || {}, templates: s.templates
      });
    } catch (e) { return null; }
  }
  var last = "";
  function sync() {
    var j = scheduleFromState();
    if (j && j !== last) { last = j; invoke("save_schedule", { json: j }).catch(function(){}); }
  }
  setInterval(sync, 5000); setTimeout(sync, 1500);

  var VOICE = { entry:"entry", lessonEnd:"lesson-end", breakStart:"break-start",
    breakEnd:"break-end", lunchExit:"lunch-exit", afternoonEntry:"afternoon-entry",
    finalExit:"final-exit", fridayEntry:"friday-entry", examStart:"exam-start",
    examEnd:"exam-end", welcome:"welcome" };
  function play(src) {
    return new Promise(function (res) {
      var a = new Audio(src); a.onended = res; a.onerror = res;
      a.play().catch(res);
    });
  }
  // Engine event: {kind:"bell"|"anthem", name, event, langMode, anthemVersion}
  listen("ranna://ring", function (e) {
    var p = e.payload || {};
    if (p.kind === "anthem") {
      play(p.anthemVersion === "instrumental"
        ? "assets/audio/hymne-national-maroc.mp3"
        : "assets/audio/hymne-national-maroc-voix.mp3");
      return;
    }
    var v = VOICE[p.event];
    var lang = p.langMode || "fr";
    var chain = Promise.resolve();
    if (v && lang !== "ar") chain = chain.then(function(){ return play("assets/voice-fr/cleo-" + v + ".mp3"); });
    if (v && lang !== "fr") chain = chain.then(function(){ return play("assets/voice-ar/zali-" + v + ".mp3"); });
    chain.catch(function(){});
  });
  window.RANNA_ENGINE = {
    status: function () { return invoke("engine_status"); },
    test: function () { return invoke("test_bell"); },
    setEnabled: function (on) { return invoke("set_engine_enabled", { enabled: !!on }); }
  };
  console.info("[RANNA] Tauri engine bridge active");
})();
