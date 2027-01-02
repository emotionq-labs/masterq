"use strict";
// In-app updates. Uses the helpers of app.js, which is loaded first. The check only reads a small file
// from GitHub; nothing is downloaded or installed until the user asks for it.
(() => {
  const KEY = "masterq.updateCheck";
  const RELEASES = "https://github.com/emotionq-labs/masterq/releases";
  const updater = window.__TAURI__.updater;
  if (!updater) { // not an installed app (see is_installed in lib.rs)
    $("update-settings").hidden = true;
    return;
  }
  let update = null;

  const status = (text) => i18n.live($("update-status"), text || (() => ""));

  async function check(manual) {
    if (manual) status(() => t("update.checking"));
    $("update-check").disabled = true;
    try {
      update = await updater.check({ timeout: 15000 });
      $("update-box").hidden = !update;
      if (update) {
        const { version, currentVersion: current } = update;
        i18n.live($("update-title"), () => t("update.available", { version, current }));
        $("update-notes").textContent = update.body || "";
      }
      status(update || !manual ? null : () => t("update.latest"));
    } catch (e) {
      // Being offline at startup is normal, so only an explicit check reports a failure.
      console.info("update check:", e);
      if (manual) status(() => t("update.checkFailed", { error: errorText(e), url: RELEASES }));
    } finally {
      $("update-check").disabled = state.busy;
    }
  }

  async function install() {
    if (state.busy || !update) return;
    showError(null);
    setBusy(true); // no mastering run may start while the app is about to be replaced
    $("update-later").disabled = true;
    const bar = $("update-bar");
    bar.removeAttribute("value");
    bar.hidden = false;
    let done = 0;
    try {
      await update.downloadAndInstall(({ event, data }) => {
        if (event === "Started" && data.contentLength) {
          bar.max = data.contentLength;
          bar.value = 0;
        } else if (event === "Progress") {
          done += data.chunkLength;
          if (bar.hasAttribute("value")) bar.value = done;
        } else if (event === "Finished") {
          status(() => t("update.installing"));
        }
      });
      // Windows never gets here: its installer closes the app and starts the new version.
      await invoke("restart");
    } catch (e) {
      status(null);
      showError(() => t("update.failed", { error: errorText(e), url: RELEASES }));
      bar.hidden = true;
      $("update-later").disabled = false;
      setBusy(false);
    }
  }

  const auto = $("update-auto");
  auto.checked = localStorage.getItem(KEY) !== "off";
  auto.addEventListener("change", () => localStorage.setItem(KEY, auto.checked ? "on" : "off"));
  $("update-check").addEventListener("click", () => check(true));
  $("update-install").addEventListener("click", install);
  $("update-later").addEventListener("click", () => { $("update-box").hidden = true; });
  if (auto.checked) check(false);
})();
