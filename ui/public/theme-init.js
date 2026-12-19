// Classic script (no module, no defer): runs before first paint so the page never flashes the wrong theme.
// Keep in step with src/theme.ts (same storage key and default).
(function () {
  var pref = "dark";
  try {
    var stored = window.localStorage.getItem("bo-theme");
    if (stored === "dark" || stored === "light" || stored === "system") pref = stored;
  } catch (e) {}
  var theme = pref;
  if (pref === "system") {
    var dark = false;
    try {
      dark = !!(window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches);
    } catch (e) {}
    theme = dark ? "dark" : "light";
  }
  var root = document.documentElement;
  root.setAttribute("data-theme", theme);
  root.style.colorScheme = theme;
})();
