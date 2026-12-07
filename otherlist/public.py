"""Public pages, embeddable forms and anonymous submissions."""

import secrets

from flask import (
    Blueprint, abort, current_app, g, redirect, render_template, request, url_for,
)
from itsdangerous import BadSignature, URLSafeTimedSerializer
from psycopg.types.json import Jsonb

from .auth import client_key
from .db import get_db
from .forms import is_open, summarize, validate_answers
from .protection import create_challenge, honeypot_filled, verify_solution

bp = Blueprint("public", __name__)


def signer(salt):
    return URLSafeTimedSerializer(current_app.secret_key, salt=salt)


def lookup(slug, lock=False):
    form = get_db().execute(
        "SELECT * FROM forms WHERE slug = %s AND status != 'draft'"
        + (" FOR UPDATE" if lock else ""),
        (slug,),
    ).fetchone()
    if not form:
        abort(404)
    return form


@bp.get("/")
def home():
    return redirect(url_for("admin.index" if g.administrator else "auth.login"))


@bp.get("/healthz")
def health():
    get_db().execute("SELECT 1")
    return "ok"


def show_form(slug, embedded):
    form = lookup(slug)
    error = ""
    if request.method == "POST":
        connection = get_db()
        try:
            payload = signer("submission").loads(request.form.get("token", ""), max_age=7200)
            if not isinstance(payload, dict):
                raise BadSignature("Invalid payload")
        except BadSignature:
            abort(400, "The form expired. Refresh and try again.")
        try:
            with connection.transaction():
                form = lookup(slug, lock=True)
                if payload.get("id") != form["id"] or payload.get("revision") != form["revision"]:
                    abort(409, "This form changed. Refresh and try again.")
                if not is_open(form):
                    abort(409, "This form is closed.")
                if form["honeypot_enabled"] and honeypot_filled(request.form):
                    abort(400, "Submission rejected.")
                if form["altcha_enabled"] and not verify_solution(
                    request.form.get("altcha", ""), payload.get("challenge"), current_app.secret_key
                ):
                    raise ValueError("Complete the local security verification and try again.")
                answers = validate_answers(form["questions"], request.form)
                voter_key = client_key(f"vote:{form['id']}") if form["prevent_duplicates"] else None
                inserted = connection.execute(
                    "INSERT INTO responses(form_id, answers, nonce, voter_key) "
                    "VALUES (%s, %s, %s, %s) ON CONFLICT DO NOTHING RETURNING id",
                    (form["id"], Jsonb(answers), payload["nonce"], voter_key),
                ).fetchone()
            if not inserted:
                return render_template("thanks.html", form=form, embedded=embedded, duplicate=True), 409
            receipt = signer("receipt").dumps({"id": form["id"], "response": inserted["id"]})
            endpoint = "public.embed_results" if embedded else "public.results"
            if form["visibility"] == "private":
                return render_template("thanks.html", form=form, embedded=embedded, duplicate=False)
            return redirect(url_for(endpoint, slug=slug, receipt=receipt), code=303)
        except ValueError as exc:
            error = str(exc)
    challenge = create_challenge(current_app.secret_key) if form["altcha_enabled"] and is_open(form) else None
    token = signer("submission").dumps({
        "id": form["id"], "revision": form["revision"], "nonce": secrets.token_urlsafe(24), "challenge": challenge,
    })
    return render_template("respond.html", form=form, embedded=embedded, token=token, challenge=challenge, open=is_open(form), error=error), 422 if error else 200


@bp.route("/p/<slug>", methods=["GET", "POST"])
def respond(slug):
    return show_form(slug, False)


@bp.route("/embed/<slug>", methods=["GET", "POST"])
def embed(slug):
    return show_form(slug, True)


def show_results(slug, embedded):
    form = lookup(slug)
    if not g.administrator or g.administrator["must_change_password"]:
        if form["visibility"] == "private":
            abort(403)
        if form["visibility"] == "after":
            try:
                receipt = signer("receipt").loads(request.args.get("receipt", ""), max_age=86400)
                if receipt.get("id") != form["id"]:
                    abort(403)
                if not get_db().execute(
                    "SELECT 1 FROM responses WHERE id = %s AND form_id = %s",
                    (receipt.get("response"), form["id"]),
                ).fetchone():
                    abort(403)
            except (BadSignature, AttributeError):
                abort(403)
    rows = get_db().execute("SELECT answers FROM responses WHERE form_id = %s", (form["id"],)).fetchall()
    return render_template("results.html", form=form, embedded=embedded, results=summarize(form["questions"], rows), total=len(rows))


@bp.get("/p/<slug>/results")
def results(slug):
    return show_results(slug, False)


@bp.get("/embed/<slug>/results")
def embed_results(slug):
    return show_results(slug, True)
