import json

import pytest
from werkzeug.datastructures import MultiDict

from otherlist.forms import parse_editor, summarize, validate_answers


def test_multiple_choice_validation_and_percentages():
    questions = [{"label": "Choose", "type": "multiple", "options": ["A", "B"], "required": True}]
    answers = validate_answers(questions, MultiDict([("q_0", "A"), ("q_0", "B")]))
    assert answers == {"0": ["A", "B"]}
    results = summarize(questions, [{"answers": answers}, {"answers": {"0": ["A"]}}])
    assert results[0]["choices"][0]["percent"] == 100
    assert results[0]["choices"][1]["percent"] == 50
    with pytest.raises(ValueError):
        validate_answers(questions, MultiDict([("q_0", "C")]))


def test_poll_must_have_one_choice_question():
    data = {
        "title": "A poll", "kind": "poll", "status": "open", "visibility": "public",
        "questions": json.dumps([{"label": "Question", "type": "text"}]),
    }
    with pytest.raises(ValueError):
        parse_editor(data)
    data["questions"] = json.dumps([{"label": "Question", "type": "single", "options": ["A", "B"]}])
    assert parse_editor(data)["slug"] == "a-poll"


def test_rating_and_optional_text():
    questions = [
        {"label": "Rate", "type": "rating", "required": True},
        {"label": "Notes", "type": "text", "required": False},
    ]
    assert validate_answers(questions, MultiDict([("q_0", "5")])) == {"0": "5"}
    with pytest.raises(ValueError):
        validate_answers(questions, MultiDict([("q_0", "6")]))
