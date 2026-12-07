(() => {
  function read(key, fallback) { try { return JSON.parse(localStorage.getItem(key)) ?? fallback; } catch (_) { return fallback; } }
  function write(key, value) { try { localStorage.setItem(key, JSON.stringify(value)); } catch (_) {} }
  const stored = read("otherlist-preview-bookmarks", []);
  const saved = new Set(Array.isArray(stored) ? stored.filter(x => typeof x === "string") : []);
  const buttons = [...document.querySelectorAll("[data-bookmark]")];
  const grid = document.getElementById("collection-grid");
  const cards = [...document.querySelectorAll("[data-collection]")];
  const search = document.getElementById("collection-search");
  const savedOnly = new URLSearchParams(location.search).get("saved") === "1";
  let kind = "all";
  function refreshBookmarks() {
    buttons.forEach(button => { const active = saved.has(button.dataset.bookmark); button.setAttribute("aria-pressed", String(active)); button.title = active ? "Remove bookmark" : "Bookmark"; });
  }
  function filter() {
    if (!grid) return;
    const term = (search?.value || "").trim().toLowerCase();
    let count = 0;
    cards.forEach(card => { const show = (!savedOnly || saved.has(card.dataset.collection)) && (kind === "all" || kind === card.dataset.kind) && card.textContent.toLowerCase().includes(term); card.hidden = !show; if(show) count++; });
    document.getElementById("empty-state").hidden = count !== 0;
    document.getElementById("result-count").textContent = count + (count === 1 ? " collection" : " collections");
  }
  buttons.forEach(button => button.addEventListener("click", () => { const id = button.dataset.bookmark; if (saved.has(id)) saved.delete(id); else saved.add(id); write("otherlist-preview-bookmarks", [...saved]); refreshBookmarks(); filter(); }));
  refreshBookmarks();
  if (!grid) return;
  if (savedOnly) document.querySelector("h1").textContent = "Bookmarks";
  const layouts = [...document.querySelectorAll("[data-layout]")];
  function layout(mode) { grid.dataset.view = mode; layouts.forEach(button => button.setAttribute("aria-pressed", String(button.dataset.layout === mode))); write("otherlist-layout", mode); }
  layout(read("otherlist-layout", "grid") === "list" ? "list" : "grid");
  layouts.forEach(button => button.addEventListener("click", () => layout(button.dataset.layout)));
  const filters = [...document.querySelectorAll("[data-filter]")];
  filters.forEach(button => button.addEventListener("click", () => { kind = button.dataset.filter; filters.forEach(b => b.setAttribute("aria-pressed", String(b === button))); filter(); }));
  search?.addEventListener("input", filter);
  filter();
})();