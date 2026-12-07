(() => {
    const root = document.documentElement;
    try {
        const saved = localStorage.getItem("otherlist-theme");
        if (saved === "light" || saved === "dark") root.dataset.theme = saved;
    } catch {}
    document.querySelector(".theme-toggle")?.addEventListener("click", () => {
        const current = root.dataset.theme || (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");
        const next = current === "dark" ? "light" : "dark";
        root.dataset.theme = next;
        try { localStorage.setItem("otherlist-theme", next); } catch {}
    });
})();
