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
const GOALS = [["streaming", "Streaming"], ["balanced", "Balanced"], ["loud", "Loud"]];

// Advanced settings: [group, [[key, label, min, max, step], ...]]. The slider and the number box share
// the range; the number box also takes values between the steps.
const GROUPS = [
  ["Loudness", [
    ["target_lufs", "Target loudness (LUFS)", -40, 0, 0.1],
    ["true_peak_dbtp", "True-peak ceiling (dBTP)", -12, 0, 0.1],
  ]],
  ["Tone and low end", [
    ["highpass_hz", "High-pass (Hz, 0 = off)", 0, 200, 1],
    ["tilt_db", "Tilt (dB, + brighter)", -6, 6, 0.1],
    ["mono_below_hz", "Bass mono below (Hz, 0 = off)", 0, 500, 1],
  ]],
  ["Compressor", [
    ["comp_threshold_db", "Threshold (dB)", -70, 0, 0.5],
    ["comp_ratio", "Ratio (1 = off)", 1, 10, 0.1],
    ["comp_attack_ms", "Attack (ms)", 0.1, 200, 0.1],
    ["comp_release_ms", "Release (ms)", 1, 2000, 1],
  ]],
  ["Limiter", [
    ["limiter_lookahead_ms", "Look-ahead (ms)", 0.1, 20, 0.1],
    ["limiter_release_ms", "Release (ms)", 1, 1000, 1],
  ]],
  ["Fades (every track)", [
    ["fade_in_secs", "Fade in (s)", 0, 30, 0.1],
    ["fade_out_secs", "Fade out (s)", 0, 30, 0.1],
  ]],
  ["Album", [
    ["gap_secs", "Gap in the continuous file (s)", 0, 30, 0.1],
    ["match_tolerance_lu", "Match tolerance (LU)", 0, 6, 0.1],
  ]],
];
const FIELDS = GROUPS.flatMap(([group, fields]) => fields.map((f) => [group, ...f]));
const SAMPLE_RATES = [44100, 48000, 88200, 96000, 176400, 192000];

// Build elements without innerHTML: file names and messages are untrusted text.
function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === "class") el.className = v;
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

function showError(msg) {
  $("error").textContent = msg || "";
  $("error-box").hidden = !msg;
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

function renderTable(table, head, rows) {
  table.replaceChildren(
    h("thead", {}, h("tr", {}, ...head.map((t) => h("th", {}, t)))),
    h("tbody", {}, ...rows.map((r) => h("tr", {}, ...r.map((c) => (c instanceof Node ? c : h("td", {}, String(c))))))),
  );
}

function buildFields() {
  $("fields").replaceChildren(...GROUPS.map(([group, fields]) =>
    h("div", { class: "group", role: "group", "aria-label": group }, h("h3", {}, group), ...fields.map(([key, label, min, max, step]) => {
      const num = h("input", { type: "number", id: `f-${key}`, min, max, step });
      const range = h("input", { type: "range", id: `r-${key}`, min, max, step, "aria-label": `${group}: ${label}` });
      num.addEventListener("input", () => { if (num.value !== "") range.value = num.value; onEdit(); });
      range.addEventListener("input", () => { num.value = range.value; onEdit(); });
      return h("div", { class: "param", id: `p-${key}` }, h("label", { for: `f-${key}` }, label), num, range);
    }))));

  // Delivery choices belong to neither mode: presets and recommendations leave them alone.
  const formats = ["wav", "flac", ...(state.caps.mp3 ? ["mp3"] : [])];
  const sel = (id, label, opts, cls = "") =>
    h("label", { class: `field ${cls}` }, label, h("select", { id }, ...opts.map(([v, t]) => h("option", { value: v }, t))));
  $("output-fields").replaceChildren(
    sel("f-output_format", "Format", formats.map((f) => [f, f])),
    sel("f-bit_depth", "Bit depth", ["16", "24", "32f"].map((b) => [b, b])),
    sel("f-sample_rate", "Sample rate", [[0, "keep original"], ...SAMPLE_RATES.map((r) => [r, `${r} Hz`])], "wide"),
    h("label", { class: "check wide" }, h("input", { type: "checkbox", id: "f-dither" }), "Dither"),
    h("div", { class: "wide", id: "keep-metadata-field" },
      h("label", { class: "check" }, h("input", { type: "checkbox", id: "f-keep_metadata", checked: "" }), "Keep cover art and metadata"),
      h("p", { class: "muted", id: "keep-metadata-note" }, "Only MP3 sources have metadata to keep.")),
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
  for (const [group, key, label, min, max] of FIELDS) {
    const raw = $(`f-${key}`).value;
    const v = Number(raw);
    if (raw === "" || !Number.isFinite(v)) throw new Error(`${group} – "${label}" is not a number`);
    if (v < min || v > max) throw new Error(`${group} – "${label}" must be between ${min} and ${max}`);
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

function describe(p) {
  return [
    ["True-peak ceiling", `${fmt(p.true_peak_dbtp)} dBTP`],
    ["High-pass", p.highpass_hz > 0 ? `${p.highpass_hz} Hz` : "off"],
    ["Tilt", `${signed(p.tilt_db)} dB`],
    ["Bass mono below", p.mono_below_hz > 0 ? `${p.mono_below_hz} Hz` : "off"],
    ["Compressor", p.comp_ratio > 1 ? `${p.comp_ratio}:1 at ${fmt(p.comp_threshold_db, 0)} dB` : "off"],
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

  for (const [goal] of GOALS) {
    $(`goal-${goal}`).checked = goal === state.goal;
    $(`goal-${goal}-lufs`).textContent = `${fmt(state.recs[goal].preset.target_lufs)} LUFS`;
  }
  $("auto-summary").replaceChildren(...describe(currentRec().preset).flatMap(([k, v]) => [h("dt", {}, k), h("dd", {}, v)]));
  const rec = auto ? currentRec() : state.baseRec;
  $("why").hidden = !rec;
  $("reasons").replaceChildren(
    ...(rec ? rec.reasons.map((t) => h("li", {}, t)) : []),
    ...(rec ? rec.warnings.map((t) => h("li", { class: "warn" }, t)) : []),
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
      value = i < running.index - 1 ? "Done" : i === running.index - 1 ? "Working" : "";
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
  $("track-note").textContent = running ? "Mastering in order" : state.report ? "LUFS after mastering" : "LUFS of the source";
}

function renderDetail() {
  const a = state.analysis[state.selected];
  const r = resultOf(state.selected);
  const before = a.loudness;
  // A finished track is compared with the target it was mastered to, not with later edits.
  const target = r ? r.target_lufs : plannedTarget();
  $("track-name").textContent = trackName(a.file);
  $("track-file").textContent = `${a.file} · ${a.sample_rate} Hz · ${a.channels === 1 ? "mono" : a.channels === 2 ? "stereo" : `${a.channels} channels`}`;
  $("lane-before").textContent = `${fmt(before.integrated_lufs)} LUFS`;
  $("lane-after").textContent = r ? `${fmt(r.after.integrated_lufs)} LUFS` : "not made yet";
  $("lane-after").classList.toggle("pending", !r);
  $("wave-before").setAttribute("d", wavePath(state.waveforms[state.selected]));
  $("wave-after").setAttribute("d", r ? wavePath(state.report.waveforms[state.selected]) : "");
  $("lane-after-wave").hidden = !r;
  $("wave-empty").hidden = !!r;
  const stats = [
    ["Loudness", fmt((r ? r.after : before).integrated_lufs), "LUFS", r ? (r.pass ? `was ${fmt(before.integrated_lufs)}` : `target ${fmt(target)}`) : `target ${fmt(target)}`],
    ["True peak", fmt((r ? r.after : before).true_peak_dbtp, 2), "dBTP", r ? `was ${fmt(before.true_peak_dbtp, 2)}` : "source"],
    ["Gain", signed(r ? r.gain_applied_db : target - before.integrated_lufs), "dB", r ? "applied" : "estimate"],
    ["LRA", fmt((r ? r.after : before).lra), "LU", r ? `was ${fmt(before.lra)}` : "source"],
    ["PLR", fmt(a.plr_db), "dB", "source"],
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
const reportErrors = (started) => started.catch((e) => showError(`Playback: ${e}`));

const ICONS = { play: "M4 1.5v13l10-6.5z", pause: "M3 2h4v12H3zM9 2h4v12H9z" };

function renderPlayer() {
  const active = player.playing || player.loading;
  $("play").setAttribute("aria-label", active ? "Pause" : "Play");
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
    ? ["File", "Before", "After (LUFS)", "True peak", "Gain", "Resampled", ""]
    : ["File", "Length", "Rate", "Ch", "LUFS", "LRA", "True peak", "PLR", "Clipped"];
  const rows = r
    ? r.tracks.map((t) => [
      h("td", { title: t.file }, t.file), fmt(t.before.integrated_lufs), fmt(t.after.integrated_lufs),
      `${fmt(t.after.true_peak_dbtp, 2)} dBTP`, `${signed(t.gain_applied_db)} dB`,
      t.resampled_from_hz ? `from ${t.resampled_from_hz} Hz` : "—",
      h("td", { class: t.pass ? "pass" : "fail" }, t.pass ? "PASS" : "FAIL"),
    ])
    : state.analysis.map((a) => [
      h("td", { title: a.file }, a.file), fmtTime(a.duration_secs), `${a.sample_rate} Hz`, a.channels,
      fmt(a.loudness.integrated_lufs), fmt(a.loudness.lra), `${fmt(a.loudness.true_peak_dbtp, 2)} dBTP`,
      `${fmt(a.plr_db)} dB`, a.clipped_samples,
    ]);
  $("table").replaceChildren(
    h("thead", {}, h("tr", {}, ...head.map((t) => h("th", { scope: "col" }, t)))),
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
  $("run").textContent = p ? "Mastering…" : r ? "Master again" : n > 1 ? `Master ${n} tracks` : "Master";
  if (p) {
    status.textContent = p.total ? `Mastering ${p.index} of ${p.total}` : "Starting…";
    sub.textContent = p.file;
    $("bar").max = p.total || 1;
    $("bar").value = Math.max(0, p.index - 1);
  } else if (r) {
    status.textContent = r.pass ? "PASS" : "FAIL";
    sub.textContent = [
      state.stale ? "Settings changed since this run" : "",
      state.dryRun ? "Dry run, nothing was written" : "",
      r.max_deviation_lu == null ? "" : `Max deviation ${fmt(r.max_deviation_lu, 2)} LU (tolerance ${fmt(r.tolerance_lu)})`,
      r.sample_rate_hz ? `${r.sample_rate_hz} Hz` : "",
      r.concat_file ? `Continuous: ${r.concat_file}` : "",
    ].filter(Boolean).join(" · ");
  } else {
    status.textContent = "Ready";
    sub.textContent = "Originals are never changed";
  }
  sub.parentElement.title = sub.textContent;
  const written = r && !p && !state.dryRun && !state.stale;
  const out = written ? `Saved in ${r.output_dir}` : `Output: ${state.outDir || "mastered/ next to the input"}`;
  $("out-dir").textContent = $("out-dir").title = out;
  $("clear-out").hidden = !state.outDir || !!p;
}

// Overall progress of a load: { fraction, index, total, file }, index counting from 1.
function showLoadProgress({ fraction, index, total, file }) {
  const percent = Math.floor(fraction * 100);
  $("load-bar").style.setProperty("--done", `${fraction * 100}%`);
  $("load-bar").setAttribute("aria-valuenow", percent);
  $("load-percent").textContent = `${percent}%`;
  $("load-file").textContent = total > 1 ? `Track ${index} of ${total}: ${file}` : "";
}

async function loadPath(path) {
  if (state.busy) return;
  showError("");
  player.pause();
  setBusy(true);
  $("analyzing-title").textContent = `Analyzing ${basename(path)}…`;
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
    $("album-info").textContent = `${n} track${n === 1 ? "" : "s"}, ${fmtTime(state.analysis.reduce((t, a) => t + a.duration_secs, 0))}`;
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
    showError(String(e));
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
  showError("");
  let preset;
  try { preset = currentPreset(); } catch (e) { return showError(e.message); }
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
    showError(String(e));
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
  $("error-dismiss").addEventListener("click", () => showError(""));
  state.caps = await invoke("capabilities");
  $("version").textContent = `MasterQ v${state.caps.version}`;
  $("lame").hidden = !state.caps.mp3;
  buildFields();
  $("goals").replaceChildren(...GOALS.map(([goal, label]) => {
    const input = h("input", { type: "radio", name: "goal", id: `goal-${goal}`, value: goal });
    input.addEventListener("change", () => setGoal(goal));
    return h("label", {}, input, h("span", {}, label, h("span", { id: `goal-${goal}-lufs` })));
  }));
  const from = $("start-from");
  from.replaceChildren(
    // Shown, never picked: the form was tuned for an earlier file.
    h("option", { value: "", hidden: "", disabled: "" }, "My settings"),
    ...GOALS.map(([goal]) => h("option", { value: `goal:${goal}` }, `Recommended, ${goal}`)),
    ...state.caps.presets.map((p) => h("option", { value: `preset:${p.name}` }, `Preset: ${p.name}`)),
  );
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
    b.textContent = "Copied";
    setTimeout(() => { b.textContent = "Copy JSON report"; }, 1500);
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

init().catch((e) => showError(String(e)));
