"use strict";
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { open } = window.__TAURI__.dialog;

const $ = (id) => document.getElementById(id);
const MODE_KEY = "masterq.mode";
const state = {
  path: null, analysis: [], recs: null, caps: null, outDir: null, report: null, busy: false,
  mode: localStorage.getItem(MODE_KEY) === "advanced" ? "advanced" : "auto",
  // Advanced mode: the preset the form started from, why it was chosen (recommendations only), and
  // whether the user has made the form their own. Until then it follows the auto recommendation.
  base: null, baseRec: null, touched: false,
};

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

const fmt = (x, d = 1) => (Number.isFinite(x) ? x.toFixed(d) : "—");
const fmtTime = (s) => `${Math.floor(s / 60)}:${String(Math.round(s % 60)).padStart(2, "0")}`;
const basename = (p) => p.split(/[\\/]/).filter(Boolean).pop() || p;

function showError(msg) {
  const el = $("error");
  el.textContent = msg || "";
  el.hidden = !msg;
}

function setBusy(busy) {
  state.busy = busy;
  for (const id of ["open-file", "open-folder", "run", "pick-out", "clear-out", "update-install", "update-check"]) $(id).disabled = busy;
}

function renderTable(table, head, rows) {
  table.replaceChildren(
    h("thead", {}, h("tr", {}, ...head.map((t) => h("th", {}, t)))),
    h("tbody", {}, ...rows.map((r) => h("tr", {}, ...r.map((c) => (c instanceof Node ? c : h("td", {}, String(c))))))),
  );
}

function buildFields() {
  $("fields").replaceChildren(...GROUPS.map(([group, fields]) =>
    h("fieldset", {}, h("legend", {}, group), h("div", { class: "params" }, ...fields.map(([key, label, min, max, step]) => {
      const num = h("input", { type: "number", id: `f-${key}`, min, max, step });
      const range = h("input", { type: "range", id: `r-${key}`, min, max, step, "aria-label": `${group}: ${label}` });
      num.addEventListener("input", () => { if (num.value !== "") range.value = num.value; onEdit(); });
      range.addEventListener("input", () => { num.value = range.value; onEdit(); });
      return h("div", { class: "param", id: `p-${key}` }, h("label", { for: `f-${key}` }, label), range, num);
    })))));

  // Delivery choices belong to neither mode: presets and recommendations leave them alone.
  const formats = ["wav", "flac", ...(state.caps.mp3 ? ["mp3"] : [])];
  const sel = (id, label, opts) =>
    h("label", {}, label, h("select", { id }, ...opts.map(([v, t]) => h("option", { value: v }, t))));
  $("output-fields").replaceChildren(
    sel("f-output_format", "Format", formats.map((f) => [f, f])),
    sel("f-bit_depth", "Bit depth", ["16", "24", "32f"].map((b) => [b, b])),
    sel("f-sample_rate", "Sample rate", [[0, "keep original"], ...SAMPLE_RATES.map((r) => [r, `${r} Hz`])]),
    h("label", { class: "check" }, h("input", { type: "checkbox", id: "f-dither" }), "Dither"),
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
  $("preset").value = rec ? "" : p.name;
  render();
}

function isChanged(key) {
  const v = $(`f-${key}`).value;
  return v === "" || Number(v) !== state.base[key];
}

function onEdit() {
  state.touched = true;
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

const currentRec = () => state.recs && state.recs[$("goal").value];

// The preset to master with: the recommendation as is (auto) or the form (advanced).
function currentPreset() {
  return {
    ...(state.mode === "auto" ? currentRec().preset : readForm()),
    output_format: $("f-output_format").value,
    bit_depth: $("f-bit_depth").value,
    sample_rate: Number($("f-sample_rate").value),
    dither: $("f-dither").checked,
  };
}

function useRecommendation() {
  const rec = currentRec();
  state.touched = true;
  fillForm(rec.preset, rec);
}

function describe(p) {
  const signed = (x) => (x > 0 ? `+${x}` : `${x}`);
  return [
    `${fmt(p.target_lufs)} LUFS`,
    `ceiling ${fmt(p.true_peak_dbtp)} dBTP`,
    p.highpass_hz > 0 ? `high-pass ${p.highpass_hz} Hz` : "high-pass off",
    p.tilt_db === 0 ? "tilt 0" : `tilt ${signed(p.tilt_db)} dB`,
    p.mono_below_hz > 0 ? `bass mono below ${p.mono_below_hz} Hz` : "bass mono off",
    p.comp_ratio > 1 ? `compressor ${p.comp_ratio}:1 @ ${p.comp_threshold_db} dB` : "compressor off",
  ].join(" · ");
}

function setMode(mode) {
  state.mode = mode;
  localStorage.setItem(MODE_KEY, mode);
  followRecommendation();
  render();
}

// An untouched advanced form shows what auto mode would do, so it is a starting point to fine-tune.
function followRecommendation() {
  const rec = currentRec();
  if (rec && !state.touched) fillForm(rec.preset, rec);
}

// Everything that depends on the mode, the goal or edits in the form.
function render() {
  const auto = state.mode === "auto";
  document.querySelector(`input[name="mode"][value="${state.mode}"]`).checked = true;
  $("mode-hint").textContent = auto
    ? "Pick a goal. The settings come from the analysis of your audio."
    : "Start from a preset or the recommendation, then fine-tune every value.";
  for (const id of ["preset-field", "recommend", "reset", "fields"]) $(id).hidden = auto;
  $("auto-summary").hidden = !auto;

  const rec = auto ? currentRec() : state.baseRec;
  $("auto-summary").textContent = auto && rec ? describe(rec.preset) : "";
  $("reasons").replaceChildren(
    ...(rec ? rec.reasons.map((t) => h("li", {}, t)) : []),
    ...(rec ? rec.warnings.map((t) => h("li", { class: "warn" }, `! ${t}`)) : []),
  );
  let changed = false;
  for (const [, key] of FIELDS) {
    const c = isChanged(key);
    $(`p-${key}`).classList.toggle("changed", c);
    changed ||= c;
  }
  $("reset").disabled = !changed;
}

function renderAnalysis(list) {
  renderTable(
    $("analysis"),
    ["File", "Length", "Rate", "Ch", "LUFS", "LRA", "True peak", "PLR", "Clipped"],
    list.map((a) => [
      a.file, fmtTime(a.duration_secs), `${a.sample_rate} Hz`, a.channels,
      fmt(a.loudness.integrated_lufs), fmt(a.loudness.lra), `${fmt(a.loudness.true_peak_dbtp, 2)} dBTP`,
      `${fmt(a.plr_db)} dB`, a.clipped_samples,
    ]),
  );
}

async function loadPath(path) {
  if (state.busy) return;
  showError("");
  $("result-box").hidden = true;
  setBusy(true);
  $("source").textContent = `Analyzing ${path} …`;
  try {
    const loaded = await invoke("load", { path });
    state.analysis = loaded.analysis;
    state.recs = loaded.recommendations;
    state.path = path;
    $("source").textContent = path;
    renderAnalysis(state.analysis);
    $("analysis-box").hidden = false;
    $("settings-box").hidden = false;
    $("concat").disabled = state.analysis.length < 2;
    if (state.analysis.length < 2) $("concat").checked = false;
    // A tuned form is kept for the next file, but the old file's reasons no longer apply.
    state.baseRec = null;
    followRecommendation();
    render();
  } catch (e) {
    $("source").textContent = state.path || "";
    showError(String(e));
  } finally {
    setBusy(false);
  }
}

async function pick(directory) {
  const sel = await open({ directory, multiple: false });
  if (typeof sel === "string") loadPath(sel);
}

function renderResult(r) {
  state.report = r;
  const albumLine = r.max_deviation_lu == null ? "" :
    ` · max deviation ${fmt(r.max_deviation_lu, 2)} LU (tolerance ${fmt(r.tolerance_lu)})`;
  const extra = [r.sample_rate_hz ? ` · ${r.sample_rate_hz} Hz` : "", r.concat_file ? ` · continuous: ${r.concat_file}` : ""].join("");
  $("summary").replaceChildren(
    h("span", { class: r.pass ? "pass" : "fail" }, r.pass ? "PASS" : "FAIL"),
    ` — output: ${r.output_dir}${albumLine}${extra}`,
  );
  renderTable(
    $("result"),
    ["File", "Before (LUFS)", "After (LUFS)", "True peak", "Gain", "Resampled", ""],
    r.tracks.map((t) => [
      t.file, fmt(t.before.integrated_lufs), fmt(t.after.integrated_lufs),
      `${fmt(t.after.true_peak_dbtp, 2)} dBTP`, `${fmt(t.gain_applied_db)} dB`,
      t.resampled_from_hz ? `from ${t.resampled_from_hz} Hz` : "—",
      h("td", { class: t.pass ? "pass" : "fail" }, t.pass ? "PASS" : "FAIL"),
    ]),
  );
  $("result-box").hidden = false;
  $("copied").textContent = "";
}

async function run() {
  showError("");
  let preset;
  try { preset = currentPreset(); } catch (e) { return showError(e.message); }
  setBusy(true);
  $("bar").hidden = false;
  $("bar").value = 0;
  $("status").textContent = "Starting…";
  try {
    const r = await invoke("master", {
      args: { path: state.path, out_dir: state.outDir, preset, concat: $("concat").checked, dry_run: $("dry-run").checked },
    });
    renderResult(r);
    $("status").textContent = "Done";
  } catch (e) {
    $("status").textContent = "";
    showError(String(e));
  } finally {
    $("bar").hidden = true;
    setBusy(false);
  }
}

async function init() {
  state.caps = await invoke("capabilities");
  $("version").textContent = `v${state.caps.version}`;
  buildFields();
  const sel = $("preset");
  sel.replaceChildren(h("option", { value: "" }, "(recommended)"), ...state.caps.presets.map((p) => h("option", { value: p.name }, p.name)));
  fillForm(state.caps.presets[0]);
  sel.addEventListener("change", () => {
    const p = state.caps.presets.find((x) => x.name === sel.value);
    state.touched = true;
    if (p) fillForm(p);
    else useRecommendation();
  });
  for (const el of document.querySelectorAll('input[name="mode"]')) el.addEventListener("change", () => setMode(el.value));
  $("goal").addEventListener("change", () => {
    if (state.mode === "auto") followRecommendation();
    render();
  });
  $("recommend").addEventListener("click", useRecommendation);
  $("reset").addEventListener("click", () => fillForm(state.base, state.baseRec));

  $("open-file").addEventListener("click", () => pick(false));
  $("open-folder").addEventListener("click", () => pick(true));
  $("run").addEventListener("click", run);
  $("pick-out").addEventListener("click", async () => {
    const d = await open({ directory: true, multiple: false });
    if (typeof d === "string") {
      state.outDir = d;
      $("out-dir").textContent = d;
      $("clear-out").hidden = false;
    }
  });
  $("clear-out").addEventListener("click", () => {
    state.outDir = null;
    $("out-dir").replaceChildren("default: ", h("code", {}, "mastered/"), " next to the input");
    $("clear-out").hidden = true;
  });
  $("copy-report").addEventListener("click", async () => {
    await navigator.clipboard.writeText(JSON.stringify(state.report, null, 2));
    $("copied").textContent = "Copied";
  });

  await listen("master://progress", (e) => {
    const { index, total, file } = e.payload;
    $("bar").max = total;
    $("bar").value = index - 1;
    $("status").textContent = `[${index}/${total}] ${file}`;
  });
  const drop = $("drop");
  await listen("tauri://drag-enter", () => drop.classList.add("over"));
  await listen("tauri://drag-leave", () => drop.classList.remove("over"));
  await listen("tauri://drag-drop", (e) => {
    drop.classList.remove("over");
    const paths = e.payload.paths || [];
    if (paths.length) loadPath(paths[0]);
  });
}

init().catch((e) => showError(String(e)));
