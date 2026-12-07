document.querySelectorAll("[data-copy]").forEach(button => {
    button.addEventListener("click", async () => {
        const field = document.getElementById(button.dataset.copy);
        try {
            await navigator.clipboard.writeText(field.value);
        } catch {
            field.focus();
            field.select();
            if (!document.execCommand("copy")) return;
        }
        const previous = button.textContent;
        button.textContent = "Copied";
        setTimeout(() => { button.textContent = previous; }, 1500);
    });
});

document.querySelectorAll("form[data-confirm]").forEach(form => {
    form.addEventListener("submit", event => {
        if (!confirm(form.dataset.confirm)) event.preventDefault();
    });
});
