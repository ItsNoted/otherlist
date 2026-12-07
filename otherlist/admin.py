"""Administrator form builder, sharing links and results export."""

import csv
import io
from html import escape
import json

from flask import (
    Blueprint, abort, current_app, redirect, render_template, request,
    Response, url_for,
)
from psycopg.errors import UniqueViolation
from psycopg.types.json import Jsonb

from .auth import check_csrf, required
from .db import get_db
from .forms import parse_editor, summarize

bp = Blueprint("admin", __name__, url_prefix="/admin")


def find_form(form_id, lock=False):
    form = get_db().execute(
        "SELECT * FROM forms WHERE id = %s" + (" FOR UPDATE" if lock else ""),
        (form_id,),
    ).fetchone()
    if not form:
        abort(404)
    return form


@bp.get("/")
@required
def index():
    forms = get_db().execute(
        "SELECT f.*, (SELECT count(*) FROM responses r WHERE r.form_id = f.id) AS total "
        "FROM forms f ORDER BY f.updated_at DESC"
    ).fetchall()
    return render_template("dashboard.html", forms=forms)


@bp.route("/new", methods=["GET", "POST"])
@bp.route("/<int:form_id>/edit", methods=["GET", "POST"])
@required
def edit(form_id=None):
    form = find_form(form_id) if form_id else {
        "kind": request.args.get("kind", "poll") if request.args.get("kind") in {"poll", "survey"} else "poll",
        "title": "", "slug": "", "description": "", "status": "draft",
        "visibility": "after" if request.args.get("kind") != "survey" else "private",
        "prevent_duplicates": True, "altcha_enabled": True,
        "honeypot_enabled": True, "closes_at": None,
        "questions": [{"label": "", "type": "single", "options": ["", ""], "required": True}],
    }
    error = ""
    if request.method == "POST":
        check_csrf()
        connection = get_db()
        try:
            data = parse_editor(request.form)
            with connection.transaction():
                if form_id:
                    previous = find_form(form_id, lock=True)
                    has_responses = connection.execute(
                        "SELECT 1 FROM responses WHERE form_id = %s LIMIT 1", (form_id,)
                    ).fetchone()
                    if has_responses and (previous["questions"] != data["questions"] or previous["kind"] != data["kind"] or previous["prevent_duplicates"] != data["prevent_duplicates"]):
                        raise ValueError("Questions and duplicate settings cannot change after responses arrive. Create a new form instead.")
                    if previous["status"] != "draft" and previous["slug"] != data["slug"]:
                        raise ValueError("Published links cannot change.")
                    if previous["status"] != "draft" and data["status"] == "draft":
                        raise ValueError("Close a published form rather than reverting it to a draft.")
                    connection.execute(
                        "UPDATE forms SET slug=%s, kind=%s, title=%s, description=%s, questions=%s, "
                        "status=%s, visibility=%s, prevent_duplicates=%s, closes_at=%s, "
                        "altcha_enabled=%s, honeypot_enabled=%s, revision=revision+1, updated_at=now() WHERE id=%s",
                        (data["slug"], data["kind"], data["title"], data["description"], Jsonb(data["questions"]),
                         data["status"], data["visibility"], data["prevent_duplicates"], data["closes_at"],
                         data["altcha_enabled"], data["honeypot_enabled"], form_id),
                    )
                else:
                    form_id = connection.execute(
                        "INSERT INTO forms(slug,kind,title,description,questions,status,visibility,prevent_duplicates,closes_at,altcha_enabled,honeypot_enabled) "
                        "VALUES (%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s) RETURNING id",
                        (data["slug"], data["kind"], data["title"], data["description"], Jsonb(data["questions"]),
                         data["status"], data["visibility"], data["prevent_duplicates"], data["closes_at"],
                         data["altcha_enabled"], data["honeypot_enabled"]),
                    ).fetchone()["id"]
            return redirect(url_for("admin.share", form_id=form_id))
        except UniqueViolation:
            error = "That URL slug is already in use."
        except ValueError as exc:
            error = str(exc)
    if error:
        for key in ("title", "slug", "description", "kind", "status", "visibility"):
            form[key] = request.form.get(key, form[key])
        for key in ("prevent_duplicates", "altcha_enabled", "honeypot_enabled"):
            form[key] = request.form.get(key) == "on"
        form["closes_at_input"] = request.form.get("closes_at", "")
        try:
            submitted = json.loads(request.form.get("questions", "[]"))
            if isinstance(submitted, list) and all(isinstance(q, dict) for q in submitted):
                form["questions"] = submitted
        except ValueError:
            pass
    return render_template("builder.html", form=form, form_id=form_id, error=error), 422 if error else 200


@bp.get("/<int:form_id>/share")
@required
def share(form_id):
    form = find_form(form_id)
    base = current_app.config["PUBLIC_BASE_URL"] or request.url_root.rstrip("/")
    public_url = base + url_for("public.respond", slug=form["slug"])
    embed_url = base + url_for("public.embed", slug=form["slug"])
    results_url = base + url_for("public.results", slug=form["slug"])
    embed_code = (
        f'<iframe src="{escape(embed_url, quote=True)}" '
        f'title="{escape(form["title"], quote=True)}" width="100%" height="520" '
        'loading="lazy" style="border:0"></iframe>'
    )
    return render_template("share.html", form=form, public_url=public_url, embed_url=embed_url, results_url=results_url, embed_code=embed_code)


@bp.get("/<int:form_id>/results")
@required
def results(form_id):
    form = find_form(form_id)
    rows = get_db().execute(
        "SELECT answers, submitted_at FROM responses WHERE form_id = %s ORDER BY id DESC",
        (form_id,),
    ).fetchall()
    return render_template("admin_results.html", form=form, results=summarize(form["questions"], rows), total=len(rows), responses=rows)


def safe_cell(value):
    text = str(value)
    if text.lstrip().startswith(("=", "+", "-", "@")) or text.startswith(("\t", "\r", "\n")):
        return "'" + text
    return text


@bp.get("/<int:form_id>/export.csv")
@required
def export(form_id):
    form = find_form(form_id)
    rows = get_db().execute(
        "SELECT answers, submitted_at FROM responses WHERE form_id = %s ORDER BY id",
        (form_id,),
    ).fetchall()
    output = io.StringIO()
    writer = csv.writer(output)
    writer.writerow(["Submitted (UTC)"] + [safe_cell(q["label"]) for q in form["questions"]])
    for row in rows:
        values = []
        for index in range(len(form["questions"])):
            value = row["answers"].get(str(index), "")
            values.append(safe_cell("; ".join(value) if isinstance(value, list) else value))
        writer.writerow([row["submitted_at"].isoformat()] + values)
    return Response(output.getvalue(), mimetype="text/csv", headers={"Content-Disposition": f'attachment; filename="{form["slug"]}.csv"'})


@bp.post("/<int:form_id>/delete")
@required
def delete(form_id):
    check_csrf()
    connection = get_db()
    with connection.transaction():
        connection.execute("DELETE FROM forms WHERE id = %s", (form_id,))
    return redirect(url_for("admin.index"))
