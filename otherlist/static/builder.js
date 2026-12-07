(() => {
    const form = document.querySelector("#builder-form");
    if (!form) return;
    const hidden = document.querySelector("#questions-data");
    const container = document.querySelector("#questions");
    const kind = document.querySelector("#form-kind");
    const add = document.querySelector("#add-question");
    let questions;
    try { questions = JSON.parse(hidden.value); } catch { questions = []; }

    function element(tag, className, text) {
        const node = document.createElement(tag);
        if (className) node.className = className;
        if (text !== undefined) node.textContent = text;
        return node;
    }

    function label(text, input) {
        const wrapper = element("label", "", text);
        wrapper.append(input);
        return wrapper;
    }

    function button(text, action, disabled = false) {
        const node = element("button", "secondary small-button", text);
        node.type = "button";
        node.disabled = disabled;
        node.addEventListener("click", action);
        return node;
    }

    function sync() {
        hidden.value = JSON.stringify(questions);
    }

    function move(from, to) {
        [questions[from], questions[to]] = [questions[to], questions[from]];
        render();
    }

    function render() {
        container.replaceChildren();
        add.hidden = kind.value === "poll";
        add.disabled = questions.length >= 50;
        questions.forEach((question, index) => {
            const card = element("section", "panel stack question-card");
            const heading = element("div", "section-heading");
            heading.append(element("h3", "", kind.value === "poll" ? "Poll question" : "Question " + (index + 1)));
            const controls = element("div", "actions");
            controls.append(
                button("↑", () => move(index, index - 1), index === 0),
                button("↓", () => move(index, index + 1), index === questions.length - 1),
                button("Remove", () => { questions.splice(index, 1); render(); }, questions.length === 1)
            );
            if (kind.value === "survey") heading.append(controls);
            card.append(heading);

            const prompt = element("input");
            prompt.value = typeof question.label === "string" ? question.label : "";
            prompt.required = true;
            prompt.maxLength = 500;
            prompt.placeholder = "Enter a question";
            prompt.addEventListener("input", () => { question.label = prompt.value; sync(); });
            const questionFields = element("div", "question-fields");
            questionFields.append(label("Question", prompt));

            const type = element("select");
            const types = [["single", "Single choice"], ["multiple", "Multiple choice"]];
            if (kind.value === "survey") types.push(["text", "Written response"], ["rating", "Rating (1–5)"]);
            for (const [value, name] of types) {
                const option = element("option", "", name);
                option.value = value;
                type.append(option);
            }
            if (!types.some(([value]) => value === question.type)) question.type = "single";
            type.value = question.type;
            type.addEventListener("change", () => {
                question.type = type.value;
                if (["single", "multiple"].includes(question.type) && (!Array.isArray(question.options) || question.options.length < 2)) question.options = ["", ""];
                render();
            });
            questionFields.append(label("Answer type", type));
            card.append(questionFields);

            if (["single", "multiple"].includes(question.type)) {
                if (!Array.isArray(question.options)) question.options = ["", ""];
                const choices = element("div", "stack choices");
                choices.append(element("span", "field-label", "Choices"));
                question.options.forEach((value, choiceIndex) => {
                    const row = element("div", "choice-row");
                    const input = element("input");
                    input.value = typeof value === "string" ? value : "";
                    input.placeholder = "Option " + (choiceIndex + 1);
                    input.setAttribute("aria-label", input.placeholder);
                    input.maxLength = 200;
                    input.required = true;
                    input.addEventListener("input", () => { question.options[choiceIndex] = input.value; sync(); });
                    const marker = element("span", "choice-marker");
                    marker.classList.toggle("square", question.type === "multiple");
                    marker.setAttribute("aria-hidden", "true");
                    const remove = button("×", () => { question.options.splice(choiceIndex, 1); render(); }, question.options.length <= 2);
                    remove.setAttribute("aria-label", "Remove choice " + (choiceIndex + 1));
                    row.append(marker, input, remove);
                    choices.append(row);
                });
                choices.append(button("+ Add choice", () => { question.options.push(""); render(); }, question.options.length >= 30));
                card.append(choices);
            }
            const required = element("input");
            required.type = "checkbox";
            required.checked = kind.value === "poll" || question.required !== false;
            required.disabled = kind.value === "poll";
            required.addEventListener("change", () => { question.required = required.checked; sync(); });
            const requiredLabel = element("label", "check");
            requiredLabel.append(required, document.createTextNode("Required question"));
            if (kind.value === "survey") card.append(requiredLabel);
            container.append(card);
        });
        sync();
    }

    add.addEventListener("click", () => {
        questions.push({label: "", type: "single", options: ["", ""], required: true});
        render();
    });
    kind.addEventListener("change", () => {
        if (kind.value === "poll" && questions.length > 1) {
            if (!confirm("Switching to a poll keeps only the first question. Continue?")) {
                kind.value = "survey";
                return;
            }
            questions = questions.slice(0, 1);
        }
        render();
    });
    form.addEventListener("submit", sync);
    if (!Array.isArray(questions) || !questions.length) questions = [{label: "", type: "single", options: ["", ""], required: true}];
    render();
})();
