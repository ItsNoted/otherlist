import base64
import hashlib
import json
import os
import re
import uuid
from html import unescape

import psycopg
import pytest
from psycopg import sql
from psycopg.conninfo import make_conninfo

from otherlist import create_app


@pytest.fixture()
def app(monkeypatch):
    url = os.environ.get("OTHERLIST_TEST_DATABASE_URL")
    if not url:
        pytest.skip("Set OTHERLIST_TEST_DATABASE_URL to a dedicated test database.")
    schema = "test_" + uuid.uuid4().hex
    with psycopg.connect(url, autocommit=True) as connection:
        connection.execute(sql.SQL("CREATE SCHEMA {}").format(sql.Identifier(schema)))
        try:
            monkeypatch.setenv("DATABASE_URL", make_conninfo(url, options=f"-c search_path={schema}"))
            monkeypatch.setenv("OTHERLIST_INITIAL_PASSWORD", "otherlist")
            yield create_app({"TESTING": True, "SESSION_COOKIE_SECURE": False, "PUBLIC_BASE_URL": "https://polls.example.test"})
        finally:
            connection.execute(sql.SQL("DROP SCHEMA {} CASCADE").format(sql.Identifier(schema)))


def hidden(response, name):
    match = re.search(fr'name="{name}" value="([^"]+)"', response.get_data(as_text=True))
    assert match, response.get_data(as_text=True)
    return unescape(match.group(1))


def authenticate(client):
    assert client.get("/admin/").status_code == 302
    response = client.post("/login", data={
        "csrf": hidden(client.get("/login"), "csrf"), "username": "otherlist", "password": "otherlist",
    })
    assert response.location.endswith("/account/password")
    assert client.get("/admin/").location.endswith("/account/password")
    csrf = hidden(client.get("/account/password"), "csrf")
    response = client.post("/account/password", data={
        "csrf": csrf, "current": "otherlist", "password": "secure-password-123", "confirm": "secure-password-123",
    })
    assert response.location.endswith("/admin/")
    assert client.get("/admin/").status_code == 200


def create_form(client, slug, kind, questions, visibility, status="open", protected=False):
    csrf = hidden(client.get(f"/admin/new?kind={kind}"), "csrf")
    response = client.post("/admin/new", data={
        "csrf": csrf, "title": slug, "slug": slug, "kind": kind, "description": "",
        "status": status, "visibility": visibility, "prevent_duplicates": "on",
        "questions": json.dumps(questions),
        **({"altcha_enabled": "on", "honeypot_enabled": "on"} if protected else {}),
    })
    assert response.status_code == 302, response.get_data(as_text=True)
    return int(response.location.split("/")[-2])


def test_poll_embed_and_results(app):
    admin = app.test_client()
    authenticate(admin)
    question = {"label": "Pick one", "type": "single", "options": ["A", "B"], "required": True}
    form_id = create_form(admin, "test-poll", "poll", [question], "after")
    share = admin.get(f"/admin/{form_id}/share")
    assert b"https://polls.example.test/embed/test-poll" in share.data
    visitor = app.test_client()
    assert visitor.get("/p/test-poll/results").status_code == 403
    page = visitor.get("/embed/test-poll")
    assert page.status_code == 200
    assert "frame-ancestors *" in page.headers["Content-Security-Policy"]
    assert "X-Frame-Options" not in page.headers
    assert visitor.get("/p/test-poll").headers["X-Frame-Options"] == "DENY"
    token = hidden(page, "token")
    assert visitor.post("/embed/test-poll", data={"token": token, "q_0": "C"}).status_code == 422
    vote = visitor.post("/embed/test-poll", data={"token": token, "q_0": "A"})
    assert vote.status_code == 303
    result = visitor.get(vote.location)
    assert result.status_code == 200
    assert b"100.0%" in result.data
    assert visitor.post("/embed/test-poll", data={"token": token, "q_0": "B"}).status_code == 409
    assert b"test-poll" in admin.get("/admin/").data
    assert b"Pick one" in admin.get(f"/admin/{form_id}/export.csv").data
    # Changing the question after receiving an answer must be rejected.
    csrf = hidden(admin.get(f"/admin/{form_id}/edit"), "csrf")
    question["options"] = ["C", "D"]
    response = admin.post(f"/admin/{form_id}/edit", data={
        "csrf": csrf, "title": "test-poll", "slug": "test-poll", "kind": "poll",
        "status": "open", "visibility": "after", "prevent_duplicates": "on",
        "questions": json.dumps([question]),
    })
    assert response.status_code == 422


def test_survey_privacy_and_drafts(app):
    admin = app.test_client()
    authenticate(admin)
    questions = [
        {"label": "Rating", "type": "rating", "required": True},
        {"label": "Feedback", "type": "text", "required": True},
    ]
    form_id = create_form(admin, "private-survey", "survey", questions, "private")
    create_form(admin, "draft-survey", "survey", questions, "private", "draft")
    visitor = app.test_client()
    assert visitor.get("/p/draft-survey").status_code == 404
    page = visitor.get("/p/private-survey")
    response = visitor.post("/p/private-survey", data={
        "token": hidden(page, "token"), "q_0": "4", "q_1": "=PRIVATE()",
    })
    assert response.status_code == 200
    assert b"Thank you!" in response.data
    assert visitor.get("/p/private-survey/results").status_code == 403
    assert visitor.get(f"/admin/{form_id}/export.csv").status_code == 302
    export = admin.get(f"/admin/{form_id}/export.csv")
    assert b"'=PRIVATE()" in export.data
    assert b"=PRIVATE()" in admin.get(f"/admin/{form_id}/results").data


def solve(response):
    challenge = json.loads(unescape(re.search(
        r'data-challenge="([^"]+)"', response.get_data(as_text=True)
    ).group(1)))
    number = next(n for n in range(challenge["maxnumber"] + 1)
                  if hashlib.sha256(f"{challenge['salt']}{n}".encode()).hexdigest() == challenge["challenge"])
    return base64.b64encode(json.dumps({**challenge, "number": number}).encode()).decode()


def test_local_protection(app):
    admin = app.test_client()
    authenticate(admin)
    question = {"label": "Pick one", "type": "single", "options": ["A", "B"], "required": True}
    form_id = create_form(admin, "protected", "poll", [question], "public", protected=True)
    visitor = app.test_client()
    page = visitor.get("/embed/protected")
    token = hidden(page, "token")
    proof = solve(page)
    assert visitor.post("/embed/protected", data={"token": token, "q_0": "A"}).status_code == 422
    assert visitor.post("/embed/protected", data={"token": token, "altcha": proof, "contact_website": "spam", "q_0": "A"}).status_code == 400
    other = visitor.get("/embed/protected")
    assert visitor.post("/embed/protected", data={"token": hidden(other, "token"), "altcha": proof, "q_0": "A"}).status_code == 422
    assert visitor.post("/embed/protected", data={"token": token, "altcha": proof, "q_0": "A"}).status_code == 303
    assert visitor.post("/embed/protected", data={"token": token, "altcha": proof, "q_0": "A"}).status_code == 409
    new = visitor.get("/embed/protected")
    assert visitor.post("/embed/protected", data={"token": hidden(new, "token"), "altcha": solve(new), "q_0": "B"}).status_code == 409
    assert admin.get(f"/admin/{form_id}/export.csv").get_data(as_text=True).count("\n") == 2
