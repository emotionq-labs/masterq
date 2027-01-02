"use strict";
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { open } = window.__TAURI__.dialog;

const $ = (id) => document.getElementById(id);
const MODE_KEY = "masterq.mode";
const state = {
  path: null, analysis: [], paths: [], waveforms: [], recs: null, caps: null, outDir: null, report: null, busy: false,
  mode: localStorage.getItem(MODE_KEY) === "advanced" ? "advanced" : "auto",
  goal: "streaming", selected: 0,
  // While mastering: { index, total, file }, index counting from 1.
  progress: null,
  // The waveform slider being dragged, and the gains that make both sides equally loud.
  dragging: null, matched: { before: 1, after: 1 },
  // The finished run: whether it was a dry run, and whether settings changed since.
  dryRun: false, stale: false,
  // Advanced mode: the preset the form started from, why it was chosen (recommendations only), and
  // whether the user has made the form their own. Until then it follows the auto recommendation.
  base: null, baseRec: null, touched: false,
};
const player = new Player((path) => invoke("pcm", { path }));
const GOALS = ["streaming", "balanced", "loud"];

// Advanced settings: [group, [[key, min, max, step], ...]], named by the messages group.* and field.*. The slider
// and the number box share the range; the number box also takes values between the steps.
const GROUPS = [
  ["loudness", [
    ["target_lufs", -40, 0, 0.1],
    ["true_peak_dbtp", -12, 0, 0.1],
  ]],
  ["tone", [
    ["highpass_hz", 0, 200, 1],
    ["tilt_db", -6, 6, 0.1],
    ["mono_below_hz", 0, 500, 1],
  ]],
  ["compressor", [
    ["comp_threshold_db", -70, 0, 0.5],
    ["comp_ratio", 1, 10, 0.1],
    ["comp_attack_ms", 0.1, 200, 0.1],
    ["comp_release_ms", 1, 2000, 1],
  ]],
  ["limiter", [
    ["limiter_lookahead_ms", 0.1, 20, 0.1],
    ["limiter_release_ms", 1, 1000, 1],
  ]],
  ["fades", [
    ["fade_in_secs", 0, 30, 0.1],
    ["fade_out_secs", 0, 30, 0.1],
  ]],
  ["album", [
    ["gap_secs", 0, 30, 0.1],
    ["match_tolerance_lu", 0, 6, 0.1],
  ]],
];
const FIELDS = GROUPS.flatMap(([group, fields]) => fields.map((f) => [group, ...f]));
const SAMPLE_RATES = [44100, 48000, 88200, 96000, 176400, 192000];

// Build elements without innerHTML: file names and messages are untrusted text. `i18n` is the message key of
// the element's text, for elements that are not rebuilt when the language changes.
function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === "class") el.className = v;
    else if (k === "i18n") el.dataset.i18n = v;
    else el.setAttribute(k, v);
  }
  for (const kid of kids) el.append(kid);
  return el;
}

const fmt = (x, d = 1) => (Number.isFinite(x) ? x.toFixed(d).replace("-", "\u2212") : "—");
const signed = (x, d = 1) => (x > 0 ? "+" : "") + fmt(x, d);
const fmtTime = (s) => { const t = Math.round(s); return `${Math.floor(t / 60)}:${String(t % 60).padStart(2, "0")}`; };
const basename = (p) => p.split(/[\\/]/).filter(Boolean).pop() || p;
// "01 First Light.wav" -> "First Light"; the list shows its own numbers.
const trackName = (file) => {
  const stem = file.replace(/\.[^.]+$/, "");
  return stem.replace(/^\d{1,3}[\s._-]+/, "") || stem;
};

// `text` is a function, so an error on screen follows a language change; null hides it.
function showError(text) {
  i18n.live($("error"), text || (() => ""));
  $("error-box").hidden = !text;
}

// An error that carries its text as a function.
const translatedError = (text) => Object.assign(new Error(text()), { text });

// Text of a caught error: one of ours, a `Failure` of ops.rs, or anything else.
function errorText(e) {
  if (e && e.text) return e.text();
  return e && e.kind ? t(`error.${e.kind}`, [e.detail]) : String(e);
}

// One of "start", "analyzing" or "album".
function showView(name) {
  for (const id of ["start", "analyzing", "album"]) $(id).hidden = id !== name;
  $("run-bar").hidden = name !== "album";
}

function setBusy(busy) {
  state.busy = busy;
  for (const id of ["open-file", "open-folder", "start-file", "start-folder", "run", "play", "pick-out", "clear-out", "controls", "update-install", "update-check"]) $(id).disabled = busy;
  renderPlayer();
}

function buildFields() {
  $("fields").replaceChildren(...GROUPS.map(([group, fields]) =>
    h("div", { class: "group", role: "group", "data-i18n-label": `group.${group}` }, h("h3", { i18n: `group.${group}` }), ...fields.map(([key, min, max, step]) => {
      const num = h("input", { type: "number", id: `f-${key}`, min, max, step });
      const range = h("input", { type: "range", id: `r-${key}`, min, max, step, "data-i18n-label": `group.${group} field.${key}` });
      num.addEventListener("input", () => { if (num.value !== "") range.value = num.value; onEdit(); });
      range.addEventListener("input", () => { num.value = range.value; onEdit(); });
      return h("div", { class: "param", id: `p-${key}` }, h("label", { for: `f-${key}`, i18n: `field.${key}` }), num, range);
    }))));

  // Delivery choices belong to neither mode: presets and recommendations leave them alone.
  const formats = ["wav", "flac", ...(state.caps.mp3 ? ["mp3"] : [])];
  const option = (v, text = v) => h("option", { value: v }, text);
  const sel = (id, label, opts, cls = "") =>
    h("label", { class: `field ${cls}` }, h("span", { i18n: label }), h("select", { id }, ...opts));
  $("output-fields").replaceChildren(
    sel("f-output_format", "output.format", formats.map((f) => option(f))),
    sel("f-bit_depth", "output.bitDepth", ["16", "24", "32f"].map((b) => option(b))),
    sel("f-sample_rate", "output.sampleRate", [h("option", { value: 0, i18n: "output.keepRate" }), ...SAMPLE_RATES.map((r) => option(r, `${r} Hz`))], "wide"),
    h("label", { class: "check wide" }, h("input", { type: "checkbox", id: "f-dither" }), h("span", { i18n: "output.dither" })),
    h("div", { class: "wide", id: "keep-metadata-field" },
      h("label", { class: "check" }, h("input", { type: "checkbox", id: "f-keep_metadata", checked: "" }), h("span", { i18n: "output.keepMetadata" })),
      h("p", { class: "muted", id: "keep-metadata-note", i18n: "output.keepMetadataNote" })),
  );
  const p = state.caps.presets[0];
  for (const key of ["output_format", "bit_depth", "sample_rate"]) $(`f-${key}`).value = p[key];
  $("f-dither").checked = p.dither;
}

// Start the advanced form from a preset; `rec` is the recommendation it came from, if any.
function fillForm(p, rec = null) {
  state.base = p;
  state.baseRec = rec;
  for (const [, key] of FIELDS) $(`f-${key}`).value = $(`r-${key}`).value = p[key];
  $("start-from").value = rec ? `goal:${state.goal}` : `preset:${p.name}`;
  render();
}

function isChanged(key) {
  const v = $(`f-${key}`).value;
  return v === "" || Number(v) !== state.base[key];
}

function onEdit() {
  state.touched = true;
  state.stale = true;
  render();
}

function readForm() {
  const p = structuredClone(state.base);
  for (const [group, key, min, max] of FIELDS) {
    const field = () => `${t(`group.${group}`)} – "${t(`field.${key}`)}"`;
    const raw = $(`f-${key}`).value;
    const v = Number(raw);
    if (raw === "" || !Number.isFinite(v)) throw translatedError(() => t("form.notNumber", { field: field() }));
    if (v < min || v > max) throw translatedError(() => t("form.outOfRange", { field: field(), min, max }));
    p[key] = v;
  }
  return p;
}

const currentRec = () => state.recs && state.recs[state.goal];

// The preset to master with: the recommendation as is (auto) or the form (advanced).
function currentPreset() {
  return {
    ...(state.mode === "auto" ? currentRec().preset : readForm()),
    output_format: $("f-output_format").value,
    bit_depth: $("f-bit_depth").value,
    sample_rate: Number($("f-sample_rate").value),
    dither: $("f-dither").checked,
    // Offered for MP3 output only; the other formats always keep it.
    keep_metadata: $("f-output_format").value !== "mp3" || $("f-keep_metadata").checked,
  };
}

// Advanced mode: "goal:<goal>" starts from a recommendation, "preset:<name>" from a built-in preset.
function startFrom(value) {
  const [kind, name] = value.split(":");
  state.touched = true;
  state.stale = true;
  if (kind === "goal") {
    state.goal = name;
    fillForm(currentRec().preset, currentRec());
  } else {
    fillForm(state.caps.presets.find((p) => p.name === name));
  }
}

// A reason or warning of a recommendation (`Note` in masterq-core).
const noteText = (n) => (n.file ? `${n.file}: ` : "") + t(`note.${n.kind}`, n.values);

function describe(p) {
  return [
    [t("summary.truePeak"), `${fmt(p.true_peak_dbtp)} dBTP`],
    [t("summary.highpass"), p.highpass_hz > 0 ? `${p.highpass_hz} Hz` : t("off")],
    [t("summary.tilt"), `${signed(p.tilt_db)} dB`],
    [t("summary.mono"), p.mono_below_hz > 0 ? `${p.mono_below_hz} Hz` : t("off")],
    [t("summary.compressor"), p.comp_ratio > 1 ? t("summary.ratio", { ratio: p.comp_ratio, threshold: fmt(p.comp_threshold_db, 0) }) : t("off")],
  ];
}

function setMode(mode) {
  state.mode = mode;
  state.stale = true;
  localStorage.setItem(MODE_KEY, mode);
  followRecommendation();
  render();
}

function setGoal(goal) {
  state.goal = goal;
  state.stale = true;
  followRecommendation();
  render();
}

// An untouched advanced form shows what auto mode would do, so it is a starting point to fine-tune.
function followRecommendation() {
  const rec = currentRec();
  if (rec && !state.touched) fillForm(rec.preset, rec);
}

// Loudness the current settings aim for; NaN while the number box is empty or invalid.
function plannedTarget() {
  if (state.mode === "auto") return currentRec().preset.target_lufs;
  const raw = $("f-target_lufs").value;
  return raw === "" ? NaN : Number(raw);
}

// Everything that depends on the mode, the goal, the selected track, progress or edits in the form.
function render() {
  const auto = state.mode === "auto";
  document.querySelector(`input[name="mode"][value="${state.mode}"]`).checked = true;
  $("auto-panel").hidden = !auto;
  $("advanced-panel").hidden = auto;
  let changed = false;
  for (const [, key] of FIELDS) {
    const c = isChanged(key);
    $(`p-${key}`).classList.toggle("changed", c);
    changed ||= c;
  }
  $("reset").disabled = !changed;
  const mp3 = $("f-output_format").value === "mp3";
  const tagged = state.analysis.some((a) => /\.mp3$/i.test(a.file));
  $("keep-metadata-field").hidden = !mp3;
  $("f-keep_metadata").disabled = !tagged;
  $("keep-metadata-note").hidden = tagged;
  // MP3 has no bit depth.
  for (const id of ["f-bit_depth", "f-dither"]) $(id).disabled = mp3;
  if (!state.recs) return;

  for (const goal of GOALS) {
    $(`goal-${goal}`).checked = goal === state.goal;
    $(`goal-${goal}-lufs`).textContent = `${fmt(state.recs[goal].preset.target_lufs)} LUFS`;
  }
  $("auto-summary").replaceChildren(...describe(currentRec().preset).flatMap(([k, v]) => [h("dt", {}, k), h("dd", {}, v)]));
  const rec = auto ? currentRec() : state.baseRec;
  $("why").hidden = !rec;
  $("reasons").replaceChildren(
    ...(rec ? rec.reasons.map((n) => h("li", {}, noteText(n))) : []),
    ...(rec ? rec.warnings.map((n) => h("li", { class: "warn" }, noteText(n))) : []),
  );
  renderTracks();
  renderDetail();
  renderTable();
  renderStatus();
}

// Result of track `i`, if there is one. Reports are in the same order as the analysis.
const resultOf = (i) => state.report && state.report.tracks[i];

function renderTracks() {
  const running = state.progress;
  const buttons = state.analysis.map((a, i) => {
    const r = resultOf(i);
    let value = fmt(a.loudness.integrated_lufs);
    let cls = "value";
    if (running) {
      value = i < running.index - 1 ? t("tracks.done") : i === running.index - 1 ? t("tracks.working") : "";
      cls += " pass";
    } else if (r) {
      value = fmt(r.after.integrated_lufs);
      cls += r.pass ? " pass" : " fail";
    }
    const b = h("button", { class: "track", type: "button", "aria-pressed": i === state.selected, title: a.file },
      h("span", { class: "no" }, String(i + 1).padStart(2, "0")),
      h("span", {}, h("span", { class: "name" }, trackName(a.file)), h("span", { class: "len" }, fmtTime(a.duration_secs))),
      h("span", { class: cls }, value));
    b.addEventListener("click", () => {
      if (i !== state.selected) {
        const playing = player.playing || player.loading;
        state.selected = i;
        render();
        openTrack();
        if (playing) reportErrors(player.play());
      }
      $("track-list").children[i].focus();
    });
    return b;
  });
  $("track-list").replaceChildren(...buttons);
  $("track-note").textContent = t(running ? "tracks.noteRunning" : state.report ? "tracks.noteAfter" : "tracks.noteSource");
}

function renderDetail() {
  const a = state.analysis[state.selected];
  const r = resultOf(state.selected);
  const before = a.loudness;
  // A finished track is compared with the target it was mastered to, not with later edits.
  const target = r ? r.target_lufs : plannedTarget();
  $("track-name").textContent = trackName(a.file);
  $("track-file").textContent = `${a.file} · ${a.sample_rate} Hz · ${a.channels === 1 ? t("detail.mono") : a.channels === 2 ? t("detail.stereo") : t("detail.channels", { n: a.channels })}`;
  $("lane-before").textContent = `${fmt(before.integrated_lufs)} LUFS`;
  $("lane-after").textContent = r ? `${fmt(r.after.integrated_lufs)} LUFS` : t("detail.notMade");
  $("lane-after").classList.toggle("pending", !r);
  $("wave-before").setAttribute("d", wavePath(state.waveforms[state.selected]));
  $("wave-after").setAttribute("d", r ? wavePath(state.report.waveforms[state.selected]) : "");
  $("lane-after-wave").hidden = !r;
  $("wave-empty").hidden = !!r;
  const was = (x, d) => t("stat.was", { value: fmt(x, d) });
  const stats = [
    [t("stat.loudness"), fmt((r ? r.after : before).integrated_lufs), "LUFS", r && r.pass ? was(before.integrated_lufs) : t("stat.target", { value: fmt(target) })],
    [t("stat.truePeak"), fmt((r ? r.after : before).true_peak_dbtp, 2), "dBTP", r ? was(before.true_peak_dbtp, 2) : t("stat.source")],
    [t("stat.gain"), signed(r ? r.gain_applied_db : target - before.integrated_lufs), "dB", t(r ? "stat.applied" : "stat.estimate")],
    ["LRA", fmt((r ? r.after : before).lra), "LU", r ? was(before.lra) : t("stat.source")],
    ["PLR", fmt(a.plr_db), "dB", t("stat.source")],
  ];
  $("stats").replaceChildren(...stats.map(([k, v, unit, sub]) => h("div", {},
    h("dt", {}, k), h("dd", { class: "num" }, v, " ", h("span", { class: "unit" }, unit)), h("dd", { class: "sub" }, sub))));
}

// Give the player the selected track: the original, and the master if a file was written.
function openTrack() {
  const i = state.selected;
  const r = resultOf(i);
  const out = r && state.report.outputs[i];
  const { duration_secs: duration, loudness } = state.analysis[i];
  player.open({ path: state.paths[i], duration }, out ? { path: out, duration } : null);
  // Equal loudness turns the louder side down, never the quieter one up, so nothing can clip.
  const lufs = { before: loudness.integrated_lufs, after: out ? r.after.integrated_lufs : loudness.integrated_lufs };
  const low = Math.min(lufs.before, lufs.after);
  state.matched = { before: 10 ** ((low - lufs.before) / 20), after: 10 ** ((low - lufs.after) / 20) };
  applyMatch();
}

const applyMatch = () => player.setGains($("match").checked ? state.matched : { before: 1, after: 1 });

// Playback errors (a file that was moved or deleted) end up in the error notice.
const reportErrors = (started) => started.catch((e) => showError(() => t("player.failed", { error: errorText(e) })));

const ICONS = { play: "M4 1.5v13l10-6.5z", pause: "M3 2h4v12H3zM9 2h4v12H9z" };

function renderPlayer() {
  const active = player.playing || player.loading;
  $("play").setAttribute("aria-label", t(active ? "player.pause" : "player.play"));
  $("play").classList.toggle("loading", player.loading);
  $("play-icon").setAttribute("d", active ? ICONS.pause : ICONS.play);
  const both = player.has("after");
  for (const el of document.querySelectorAll('input[name="side"]')) {
    el.checked = el.value === player.side;
    el.disabled = state.busy || !player.has(el.value);
  }
  for (const id of ["sync", "match"]) $(id).disabled = !both;
  for (const side of ["before", "after"]) {
    $(`seek-${side}`).max = player.duration(side);
    $(`seek-${side}`).disabled = state.busy || !player.has(side);
    $(`lane-${side}-wave`).parentElement.classList.toggle("quiet", both && side !== player.side);
  }
  drawPosition();
}

let frame = 0;
function drawPosition() {
  cancelAnimationFrame(frame);
  for (const side of ["before", "after"]) {
    const seek = $(`seek-${side}`);
    // While the pointer drags, the line follows the pointer.
    const at = seek === state.dragging ? Number(seek.value) : player.position(side);
    const total = player.duration(side);
    $(`lane-${side}-wave`).style.setProperty("--done", `${total ? (at / total) * 100 : 0}%`);
    if (seek !== state.dragging) seek.value = at;
    seek.setAttribute("aria-valuetext", fmtTime(at));
  }
  $("time").textContent = `${fmtTime(Math.floor(player.position(player.side)))} / ${fmtTime(player.duration(player.side))}`;
  if (player.playing) frame = requestAnimationFrame(drawPosition);
}

function initPlayer() {
  player.addEventListener("change", renderPlayer);
  $("play").addEventListener("click", () => (player.playing || player.loading ? player.pause() : reportErrors(player.play())));
  for (const el of document.querySelectorAll('input[name="side"]')) el.addEventListener("change", () => reportErrors(player.select(el.value)));
  $("sync").addEventListener("change", () => { player.sync = $("sync").checked; });
  $("match").addEventListener("change", applyMatch);
  for (const side of ["before", "after"]) {
    const seek = $(`seek-${side}`);
    seek.addEventListener("pointerdown", () => { state.dragging = seek; });
    seek.addEventListener("input", () => {
      if (state.dragging === seek) drawPosition();
      else reportErrors(player.seek(side, Number(seek.value))); // arrow keys
    });
    // A click, or the end of a drag (also outside the waveform), plays that side from there.
    document.addEventListener("pointerup", () => {
      if (state.dragging !== seek) return;
      state.dragging = null;
      reportErrors(player.play(side, Number(seek.value)));
    });
  }
  document.addEventListener("pointercancel", () => { state.dragging = null; drawPosition(); });
}

function renderTable() {
  const r = state.report;
  const head = r
    ? [t("table.file"), t("table.before"), t("table.after"), t("stat.truePeak"), t("stat.gain"), t("table.resampled"), ""]
    : [t("table.file"), t("table.length"), t("table.rate"), t("table.channels"), "LUFS", "LRA", t("stat.truePeak"), "PLR", t("table.clipped")];
  const rows = r
    ? r.tracks.map((x) => [
      h("td", { title: x.file }, x.file), fmt(x.before.integrated_lufs), fmt(x.after.integrated_lufs),
      `${fmt(x.after.true_peak_dbtp, 2)} dBTP`, `${signed(x.gain_applied_db)} dB`,
      x.resampled_from_hz ? t("table.from", { rate: x.resampled_from_hz }) : "—",
      h("td", { class: x.pass ? "pass" : "fail" }, t(x.pass ? "pass" : "fail")),
    ])
    : state.analysis.map((a) => [
      h("td", { title: a.file }, a.file), fmtTime(a.duration_secs), `${a.sample_rate} Hz`, a.channels,
      fmt(a.loudness.integrated_lufs), fmt(a.loudness.lra), `${fmt(a.loudness.true_peak_dbtp, 2)} dBTP`,
      `${fmt(a.plr_db)} dB`, a.clipped_samples,
    ]);
  $("table").replaceChildren(
    h("thead", {}, h("tr", {}, ...head.map((text) => h("th", { scope: "col" }, text)))),
    h("tbody", {}, ...rows.map((row) => h("tr", {}, ...row.map((c) => (c instanceof Node ? c : h("td", {}, String(c))))))),
  );
}

function renderStatus() {
  const { progress: p, report: r } = state;
  const n = state.analysis.length;
  const status = $("status");
  const sub = $("status-sub");
  status.className = r && !p ? (r.pass ? "pass" : "fail") : "";
  $("bar").hidden = !p;
  $("copy-report").hidden = !r || !!p;
  $("run").textContent = p ? t("run.running") : r ? t("run.again") : n > 1 ? t("run.masterMany", { n }) : t("run.master");
  if (p) {
    status.textContent = p.total ? t("status.track", p) : t("status.starting");
    sub.textContent = p.file;
    $("bar").max = p.total || 1;
    $("bar").value = Math.max(0, p.index - 1);
  } else if (r) {
    status.textContent = t(r.pass ? "pass" : "fail");
    sub.textContent = [
      state.stale ? t("status.stale") : "",
      state.dryRun ? t("status.dryRun") : "",
      r.max_deviation_lu == null ? "" : t("status.deviation", { value: fmt(r.max_deviation_lu, 2), tolerance: fmt(r.tolerance_lu) }),
      r.sample_rate_hz ? `${r.sample_rate_hz} Hz` : "",
      r.concat_file ? t("status.concat", { file: r.concat_file }) : "",
    ].filter(Boolean).join(" · ");
  } else {
    status.textContent = t("status.ready");
    sub.textContent = t("status.untouched");
  }
  sub.parentElement.title = sub.textContent;
  const written = r && !p && !state.dryRun && !state.stale;
  const out = written ? t("output.saved", { dir: r.output_dir }) : t("output.planned", { dir: state.outDir || t("output.default") });
  $("out-dir").textContent = $("out-dir").title = out;
  $("clear-out").hidden = !state.outDir || !!p;
}

// Overall progress of a load: { fraction, index, total, file }, index counting from 1.
function showLoadProgress({ fraction, index, total, file }) {
  const percent = Math.floor(fraction * 100);
  $("load-bar").style.setProperty("--done", `${fraction * 100}%`);
  $("load-bar").setAttribute("aria-valuenow", percent);
  $("load-percent").textContent = `${percent}%`;
  i18n.live($("load-file"), () => (total > 1 ? t("load.track", { index, total, file }) : ""));
}

async function loadPath(path) {
  if (state.busy) return;
  showError(null);
  player.pause();
  setBusy(true);
  i18n.live($("analyzing-title"), () => t("load.title", { name: basename(path) }));
  showLoadProgress({ fraction: 0, index: 0, total: 0, file: "" });
  showView("analyzing");
  try {
    const loaded = await invoke("load", { path });
    // Let the line reach the end before the view changes (the transition in style.css).
    await new Promise((done) => setTimeout(done, 150));
    state.analysis = loaded.analysis;
    state.waveforms = loaded.waveforms;
    state.paths = loaded.paths;
    state.recs = loaded.recommendations;
    state.path = path;
    state.report = null;
    state.stale = false;
    state.selected = 0;
    const n = state.analysis.length;
    $("album-name").textContent = basename(path);
    const time = fmtTime(state.analysis.reduce((sum, a) => sum + a.duration_secs, 0));
    i18n.live($("album-info"), () => t(n === 1 ? "tracks.one" : "tracks.many", { n, time }));
    $("concat").disabled = n < 2;
    if (n < 2) $("concat").checked = false;
    // A tuned form is kept for the next file, but the old file's reasons no longer apply.
    if (state.touched && state.baseRec) $("start-from").value = "";
    state.baseRec = null;
    followRecommendation();
    render();
    player.open(null, null); // the same file may have new content
    openTrack();
  } catch (e) {
    showError(() => errorText(e));
  } finally {
    setBusy(false);
    showView(state.path ? "album" : "start");
  }
}

async function pick(directory) {
  const sel = await open({ directory, multiple: false });
  if (typeof sel === "string") loadPath(sel);
}

async function run() {
  showError(null);
  let preset;
  try { preset = currentPreset(); } catch (e) { return showError(() => errorText(e)); }
  const dryRun = $("dry-run").checked;
  setBusy(true);
  state.report = null;
  openTrack();
  state.progress = { index: 0, total: 0, file: "" };
  render();
  try {
    state.report = await invoke("master", {
      args: { path: state.path, out_dir: state.outDir, preset, concat: $("concat").checked, dry_run: dryRun },
    });
    state.dryRun = dryRun;
    state.stale = false;
  } catch (e) {
    showError(() => errorText(e));
  } finally {
    state.progress = null;
    setBusy(false);
    render();
    openTrack();
  }
}

// Mirrored bars for a 1000 x 120 viewBox. Peaks go from 0 to 1 (full scale); silence stays a thin line.
function wavePath(peaks) {
  const step = 1000 / peaks.length;
  return peaks.map((p, i) => {
    const y = Math.max(0.8, Math.min(1, p) * 58);
    return `M${((i + 0.5) * step).toFixed(2)} ${(60 - y).toFixed(1)}V${(60 + y).toFixed(1)}`;
  }).join("");
}

// Decorative waveform of the start and analysis screens; it does not show the user's audio.
function drawWaves() {
  const peaks = [];
  for (let i = 0; i < 200; i++) {
    const x = i / 200;
    const env = 0.45 + 0.3 * Math.sin(x * 9 + 1) + ((x > 0.3 && x < 0.55) || (x > 0.7 && x < 0.92) ? 0.25 : 0);
    const noise = Math.abs(Math.sin(i * 12.9898 + 78.233) * 43758.5453) % 1;
    peaks.push(Math.max(0.12, env) * (0.55 + 0.45 * noise) * Math.min(1, x * 18, (1 - x) * 14) * 0.76);
  }
  for (const path of document.querySelectorAll(".stage .wave path")) path.setAttribute("d", wavePath(peaks));
}

function initPrefs() {
  const toggle = $("prefs-toggle");
  const panel = $("prefs");
  const show = (on) => { panel.hidden = !on; toggle.setAttribute("aria-expanded", on); };
  toggle.addEventListener("click", () => show(panel.hidden));
  document.addEventListener("pointerdown", (e) => { if (!panel.contains(e.target) && !toggle.contains(e.target)) show(false); });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !panel.hidden) { show(false); toggle.focus(); }
  });
}

async function init() {
  drawWaves();
  initPrefs();
  initPlayer();
  $("error-dismiss").addEventListener("click", () => showError(null));
  state.caps = await invoke("capabilities");
  $("version").textContent = `MasterQ v${state.caps.version}`;
  $("lame").hidden = !state.caps.mp3;
  buildFields();
  $("goals").replaceChildren(...GOALS.map((goal) => {
    const input = h("input", { type: "radio", name: "goal", id: `goal-${goal}`, value: goal });
    input.addEventListener("change", () => setGoal(goal));
    return h("label", {}, input, h("span", {}, h("span", { i18n: `goal.${goal}` }), h("span", { id: `goal-${goal}-lufs` })));
  }));
  const from = $("start-from");
  const option = (value, text) => {
    const el = h("option", { value });
    i18n.live(el, text);
    return el;
  };
  from.replaceChildren(
    // Shown, never picked: the form was tuned for an earlier file.
    h("option", { value: "", hidden: "", disabled: "", i18n: "form.mine" }),
    ...GOALS.map((goal) => option(`goal:${goal}`, () => t("form.recommended", { goal: t(`goal.${goal}`).toLowerCase() }))),
    ...state.caps.presets.map((p) => option(`preset:${p.name}`, () => t("form.preset", { name: p.name }))),
  );
  i18n.translate(document); // the elements built above
  i18n.onChange(() => { render(); renderPlayer(); });
  fillForm(state.caps.presets[0]);
  from.addEventListener("change", () => startFrom(from.value));
  for (const el of document.querySelectorAll('input[name="mode"]')) el.addEventListener("change", () => setMode(el.value));
  $("reset").addEventListener("click", () => {
    const start = from.value;
    state.stale = true;
    fillForm(state.base, state.baseRec);
    from.value = start;
  });
  // Output choices also make a finished result out of date.
  document.querySelector(".output").addEventListener("change", () => { state.stale = true; render(); });

  for (const id of ["open-file", "start-file"]) $(id).addEventListener("click", () => pick(false));
  for (const id of ["open-folder", "start-folder"]) $(id).addEventListener("click", () => pick(true));
  $("run").addEventListener("click", run);
  const setOutDir = (dir) => { state.outDir = dir; state.stale = true; render(); };
  $("pick-out").addEventListener("click", async () => {
    const d = await open({ directory: true, multiple: false });
    if (typeof d === "string") setOutDir(d);
  });
  $("clear-out").addEventListener("click", () => setOutDir(null));
  $("copy-report").addEventListener("click", async () => {
    const b = $("copy-report");
    await navigator.clipboard.writeText(JSON.stringify({ ...state.report, waveforms: undefined }, null, 2));
    b.textContent = t("report.copied");
    setTimeout(() => { b.textContent = t("report.copy"); }, 1500);
  });

  await listen("load://progress", (e) => showLoadProgress(e.payload));
  await listen("master://progress", (e) => {
    if (!state.progress) return;
    state.progress = e.payload;
    render();
  });
  const hint = (on) => { $("drop-hint").hidden = !on || state.busy; };
  await listen("tauri://drag-enter", () => hint(true));
  await listen("tauri://drag-leave", () => hint(false));
  await listen("tauri://drag-drop", (e) => {
    hint(false);
    const paths = e.payload.paths || [];
    if (paths.length) loadPath(paths[0]);
  });
}

init().catch((e) => showError(() => errorText(e)));
