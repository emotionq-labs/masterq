"use strict";
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { open } = window.__TAURI__.dialog;

const $ = (id) => document.getElementById(id);
const state = { path: null, analysis: [], caps: null, preset: null, outDir: null, report: null, busy: false };

// Numeric preset fields shown in the form: [key, label, step]
const NUM_FIELDS = [
  ["target_lufs", "Target loudness (LUFS)", 0.1],
  ["true_peak_dbtp", "True-peak ceiling (dBTP)", 0.1],
  ["highpass_hz", "High-pass (Hz, 0 = off)", 1],
  ["mono_below_hz", "Bass mono below (Hz)", 1],
  ["comp_threshold_db", "Comp threshold (dB)", 0.5],
  ["comp_ratio", "Comp ratio (0 = off)", 0.1],
  ["tilt_db", "Tilt (dB, + brighter)", 0.1],
  ["gap_secs", "Album gap (s)", 0.1],
  ["match_tolerance_lu", "Match tolerance (LU)", 0.1],
  ["sample_rate", "Sample rate (Hz, 0 = keep)", 1],
];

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
  for (const id of ["open-file", "open-folder", "recommend", "run", "pick-out", "clear-out"]) $(id).disabled = busy;
}

function renderTable(table, head, rows) {
  table.replaceChildren(
    h("thead", {}, h("tr", {}, ...head.map((t) => h("th", {}, t)))),
    h("tbody", {}, ...rows.map((r) => h("tr", {}, ...r.map((c) => (c instanceof Node ? c : h("td", {}, String(c))))))),
  );
}

function buildFields() {
  const grid = $("fields");
  grid.replaceChildren();
  for (const [key, label, step] of NUM_FIELDS) {
    grid.append(h("label", {}, label, h("input", { type: "number", id: `f-${key}`, step })));
  }
  const formats = ["wav", "flac", ...(state.caps.mp3 ? ["mp3"] : [])];
  const sel = (id, label, opts) =>
    h("label", {}, label, h("select", { id }, ...opts.map((o) => h("option", { value: o }, o))));
  grid.append(sel("f-output_format", "Format", formats), sel("f-bit_depth", "Bit depth", ["16", "24", "32f"]));
}

function fillForm(p) {
  state.preset = structuredClone(p);
  for (const [key] of NUM_FIELDS) $(`f-${key}`).value = p[key];
  $("f-output_format").value = p.output_format;
  $("f-bit_depth").value = p.bit_depth;
}

function readForm() {
  const p = structuredClone(state.preset);
  for (const [key, label] of NUM_FIELDS) {
    const v = Number($(`f-${key}`).value);
    if ($(`f-${key}`).value === "" || !Number.isFinite(v)) throw new Error(`"${label}" is not a number`);
    p[key] = v;
  }
  p.output_format = $("f-output_format").value;
  p.bit_depth = $("f-bit_depth").value;
  return p;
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
    state.analysis = await invoke("analyze", { path });
    state.path = path;
    $("source").textContent = path;
    renderAnalysis(state.analysis);
    $("analysis-box").hidden = false;
    $("settings-box").hidden = false;
    $("concat").disabled = state.analysis.length < 2;
    if (state.analysis.length < 2) $("concat").checked = false;
    $("reasons").replaceChildren();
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

async function recommend() {
  showError("");
  setBusy(true);
  try {
    const r = await invoke("recommend", { path: state.path, goal: $("goal").value });
    const keep = readFormSafe();
    fillForm({ ...state.preset, ...r.recommendation.preset, output_format: keep.output_format, bit_depth: keep.bit_depth, sample_rate: keep.sample_rate });
    $("preset").value = "";
    $("reasons").replaceChildren(
      ...r.recommendation.reasons.map((t) => h("li", {}, t)),
      ...r.recommendation.warnings.map((t) => h("li", { class: "warn" }, `! ${t}`)),
    );
  } catch (e) {
    showError(String(e));
  } finally {
    setBusy(false);
  }
}

// Output format, depth and sample rate are delivery choices, not analysis results: keep them.
function readFormSafe() {
  try { return readForm(); } catch { return state.preset; }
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
  try { preset = readForm(); } catch (e) { return showError(e.message); }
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
  sel.replaceChildren(h("option", { value: "" }, "(custom)"), ...state.caps.presets.map((p) => h("option", { value: p.name }, p.name)));
  sel.value = state.caps.presets[0].name;
  fillForm(state.caps.presets[0]);
  sel.addEventListener("change", () => {
    const p = state.caps.presets.find((x) => x.name === sel.value);
    if (p) fillForm(p);
  });

  $("open-file").addEventListener("click", () => pick(false));
  $("open-folder").addEventListener("click", () => pick(true));
  $("recommend").addEventListener("click", recommend);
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
