(() => {
    const box = document.querySelector("[data-challenge]");
    if (!box) return;
    const form = box.closest("form");
    const button = box.querySelector("[data-verify]");
    const status = box.querySelector("[data-verification-status]");
    const answer = box.querySelector('[name="altcha"]');
    let worker;
    const fail = () => {
        worker?.terminate();
        worker = null;
        button.disabled = false;
        status.textContent = "Verification failed. Try again or reload the page.";
    };
    button.addEventListener("click", () => {
        if (worker || answer.value) return;
        button.disabled = true;
        status.textContent = "Verifying…";
        try {
            worker = new Worker(box.dataset.worker);
            worker.onerror = fail;
            worker.onmessage = ({data}) => {
                if (data.error) return fail();
                answer.value = btoa(JSON.stringify(data));
                worker.terminate();
                worker = null;
                button.textContent = "Verified";
                status.textContent = "Verification complete.";
            };
            worker.postMessage(JSON.parse(box.dataset.challenge));
        } catch {
            fail();
        }
    });
    form.addEventListener("submit", event => {
        if (!answer.value) {
            event.preventDefault();
            status.textContent = "Verify locally before submitting.";
            button.focus();
        }
    });
})();
