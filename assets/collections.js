(() => {
  function read(key, fallback) { try { return JSON.parse(localStorage.getItem(key)) ?? fallback; } catch (_) { return fallback; } }
  function write(key, value) { try { localStorage.setItem(key, JSON.stringify(value)); } catch (_) {} }
  const stored = read("otherlist-preview-bookmarks", []);
  const csrf = document.querySelector(\'meta[name="otherlist-csrf"]\')?.content;
  const saved = new Set(csrf ? [...document.querySelectorAll("[data-bookmark][aria-pressed=true]")].map(b => b.dataset.bookmark) : Array.isArray(stored) ? stored.filter(x => typeof x === "string") : []);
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
  buttons.forEach(button => button.addEventListener("click", async () => {
    const id=button.dataset.bookmark, next=!saved.has(id);
    if (csrf) {
      button.disabled=true;
      try {
        const response=await fetch("/bookmarks/"+encodeURIComponent(id),{method:"POST",body:new URLSearchParams({csrf,saved:String(next)}),headers:{"Accept":"application/json"}});
        if (!response.ok || !response.headers.get("content-type")?.includes("application/json")) throw new Error("Could not save");
        const result=await response.json();
        if (result.bookmarked) saved.add(id); else saved.delete(id);
        document.querySelectorAll("[data-bookmark-count]").forEach(el=>{if(el.dataset.bookmarkCount===id)el.textContent=result.count+" saved";});
      } catch (_) { alert("Could not update bookmark. Please sign in again if your session expired."); }
      finally { button.disabled=false; }
    } else {
      if(next)saved.add(id);else saved.delete(id);
      write("otherlist-preview-bookmarks",[...saved]);
    }
    refreshBookmarks();filter();
  }));
  document.querySelectorAll("form[data-confirm]").forEach(form=>form.addEventListener("submit",event=>{if(!confirm(form.dataset.confirm))event.preventDefault();}));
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