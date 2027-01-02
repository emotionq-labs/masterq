"use strict";
// App language: "system" (follow the OS) or one of LANGUAGES. The texts are in messages.js.
//   t(key, values)             the text in the current language
//   data-i18n="key"            text of an element
//   data-i18n-label="key ..."  its aria-label; several keys are joined with ": "
//   i18n.live(el, () => text)  text that depends on more than a key
// The last three are rewritten when the language changes. Loaded after the page content and before app.js.
const i18n = (() => {
  const KEY = "masterq.language";
  const stored = localStorage.getItem(KEY);
  let choice = LANGUAGES.includes(stored) ? stored : "system";
  let lang = "en";
  const lives = new Map();
  const listeners = [];

  // The first OS language the app has. Chinese is Traditional for Taiwan, Hong Kong, Macau and "Hant", else Simplified.
  function osLanguage() {
    for (const tag of navigator.languages) {
      const base = tag.toLowerCase().split("-")[0];
      if (base === "zh") return /^zh-(hant|tw|hk|mo)\b/i.test(tag) ? "zh-TW" : "zh-CN";
      if (LANGUAGES.includes(base)) return base;
    }
    return "en";
  }

  function t(key, values = {}) {
    const message = MESSAGES[key];
    if (!message) {
      console.warn("no message:", key);
      return key;
    }
    return message[LANGUAGES.indexOf(lang)].replace(/\{(\w+)\}/g, (_, name) => values[name]);
  }

  function translate(root) {
    for (const el of root.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
    for (const el of root.querySelectorAll("[data-i18n-label]")) {
      el.setAttribute("aria-label", el.dataset.i18nLabel.split(" ").map((key) => t(key)).join(": "));
    }
  }

  function live(el, text) {
    lives.set(el, text);
    el.textContent = text();
  }

  function apply() {
    lang = choice === "system" ? osLanguage() : choice;
    document.documentElement.lang = lang;
    translate(document);
    for (const [el, text] of lives) el.textContent = text();
    for (const listener of listeners) listener();
  }

  const select = document.getElementById("language");
  select.value = choice;
  select.addEventListener("change", () => {
    choice = select.value;
    localStorage.setItem(KEY, choice);
    apply();
  });
  window.addEventListener("languagechange", () => { if (choice === "system") apply(); });
  apply();

  return { t, live, translate, onChange: (listener) => listeners.push(listener) };
})();
const { t } = i18n;
