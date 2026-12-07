(() => {
  const key = "otherlist-theme", root = document.documentElement, media = matchMedia("(prefers-color-scheme: dark)");
  let mode = "system";
  try { const saved = localStorage.getItem(key); if (["light","dark","system"].includes(saved)) mode = saved; } catch (_) {}
  function apply() {
    root.dataset.theme = mode === "system" ? (media.matches ? "dark" : "light") : mode;
    const toggle = document.getElementById("theme-toggle");
    if (toggle) { const label = root.dataset.theme === "dark" ? "Switch to light mode" : "Switch to dark mode"; toggle.setAttribute("aria-label", label); toggle.title = label; }
  }
  apply();
  media.addEventListener("change", () => { if (mode === "system") apply(); });
  document.addEventListener("DOMContentLoaded", () => {
    apply();
    document.getElementById("theme-toggle")?.addEventListener("click", () => {
      mode = root.dataset.theme === "dark" ? "light" : "dark";
      try { localStorage.setItem(key, mode); } catch (_) {}
      apply();
    });
  });
})();