(() => {
  const key = "otherlist-theme";
  const allowed = ["system", "light", "dark"];
  let mode = "system";
  try {
    const stored = localStorage.getItem(key);
    if (allowed.includes(stored)) mode = stored;
  } catch (_) {}
  function apply(value) {
    if (value === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = value;
  }
  apply(mode);
  document.addEventListener("DOMContentLoaded", () => {
    const select = document.getElementById("theme-select");
    if (!select) return;
    select.value = mode;
    select.addEventListener("change", () => {
      if (!allowed.includes(select.value)) return;
      mode = select.value;
      apply(mode);
      try { localStorage.setItem(key, mode); } catch (_) {}
    });
  });
})();
