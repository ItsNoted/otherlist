"""Validation and aggregation for polls and surveys."""

import json
import re
from datetime import datetime, timezone

QUESTION_TYPES = {"single", "multiple", "text", "rating"}


def parse_editor(data):
    title = data.get("title", "").strip()
    slug = data.get("slug", "").strip() or re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    description = data.get("description", "").strip()
    kind = data.get("kind", "")
    status = data.get("status", "")
    visibility = data.get("visibility", "")
    if not 1 <= len(title) <= 180 or len(description) > 3000:
        raise ValueError("Enter a title and a description of at most 3,000 characters.")
    if len(slug) > 100 or not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", slug):
        raise ValueError("Use a URL slug containing lowercase letters, numbers and hyphens.")
    if kind not in {"poll", "survey"} or status not in {"draft", "open", "closed"}:
        raise ValueError("Invalid form type or status.")
    if visibility not in {"public", "after", "private"}:
        raise ValueError("Invalid results visibility.")
    try:
        questions = json.loads(data.get("questions", "[]"))
    except (ValueError, TypeError):
        raise ValueError("Questions could not be read.") from None
    if not isinstance(questions, list) or not 1 <= len(questions) <= 50:
        raise ValueError("Add between 1 and 50 questions.")
    cleaned = []
    for question in questions:
        if not isinstance(question, dict):
            raise ValueError("Invalid question.")
        label = question.get("label")
        qtype = question.get("type")
        options = question.get("options", [])
        if not isinstance(label, str) or not 1 <= len(label.strip()) <= 500 or not isinstance(qtype, str) or qtype not in QUESTION_TYPES:
            raise ValueError("Each question needs a label and valid type.")
        if qtype in {"single", "multiple"}:
            if not isinstance(options, list) or not 2 <= len(options) <= 30:
                raise ValueError("Choice questions need 2 to 30 options.")
            if any(not isinstance(option, str) or not 1 <= len(option.strip()) <= 200 for option in options):
                raise ValueError("Enter an option of at most 200 characters on each line.")
            options = [option.strip() for option in options]
            if len(set(options)) != len(options):
                raise ValueError("Choice options must be unique.")
        else:
            options = []
        cleaned.append({
            "label": label.strip(), "type": qtype, "options": options,
            "required": bool(question.get("required", True)),
        })
    if kind == "poll":
        if len(cleaned) != 1 or cleaned[0]["type"] not in {"single", "multiple"}:
            raise ValueError("Polls contain exactly one single or multiple-choice question.")
        cleaned[0]["required"] = True
    closes_at = None
    if data.get("closes_at"):
        try:
            closes_at = datetime.fromisoformat(data["closes_at"]).replace(tzinfo=timezone.utc)
        except ValueError:
            raise ValueError("Enter a valid UTC closing date.") from None
    return {
        "title": title, "slug": slug, "description": description,
        "kind": kind, "status": status, "visibility": visibility,
        "prevent_duplicates": data.get("prevent_duplicates") == "on",
        "altcha_enabled": data.get("altcha_enabled") == "on",
        "honeypot_enabled": data.get("honeypot_enabled") == "on",
        "closes_at": closes_at, "questions": cleaned,
    }


def validate_answers(questions, data):
    answers = {}
    for index, question in enumerate(questions):
        key = str(index)
        values = data.getlist(f"q_{index}")
        values = [value.strip() for value in values if value.strip()]
        if not values:
            if question["required"]:
                raise ValueError(f"Question {index + 1} requires an answer.")
            continue
        qtype = question["type"]
        if qtype in {"single", "multiple"}:
            if len(set(values)) != len(values) or any(value not in question["options"] for value in values):
                raise ValueError("Choose only the listed options.")
            if qtype == "single" and len(values) != 1:
                raise ValueError("Choose exactly one option.")
            answers[key] = values if qtype == "multiple" else values[0]
        elif qtype == "rating":
            if len(values) != 1 or values[0] not in {"1", "2", "3", "4", "5"}:
                raise ValueError("Choose a rating from 1 to 5.")
            answers[key] = values[0]
        else:
            if len(values) != 1 or len(values[0]) > 4000:
                raise ValueError("Written responses must be at most 4,000 characters.")
            answers[key] = values[0]
    return answers


def summarize(questions, responses):
    results = []
    for index, question in enumerate(questions):
        values = [row["answers"][str(index)] for row in responses if str(index) in row["answers"]]
        choices = question["options"] if question["type"] in {"single", "multiple"} else [str(n) for n in range(1, 6)] if question["type"] == "rating" else []
        counts = []
        for choice in choices:
            count = sum(choice in value if isinstance(value, list) else choice == value for value in values)
            counts.append({"label": choice, "count": count, "percent": round(100 * count / len(values), 1) if values else 0})
        results.append({"label": question["label"], "type": question["type"], "answered": len(values), "choices": counts})
    return results


def is_open(form):
    return form["status"] == "open" and (
        form["closes_at"] is None or form["closes_at"] > datetime.now(timezone.utc)
    )
