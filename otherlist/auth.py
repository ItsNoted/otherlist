"""Administrator authentication and session protection."""

import hashlib
import hmac
import secrets
from functools import wraps

from flask import (
    Blueprint, abort, current_app, g, redirect, render_template,
    request, session, url_for,
)
from werkzeug.security import check_password_hash, generate_password_hash

from .db import get_db

bp = Blueprint("auth", __name__)


def csrf_token():
    if "csrf" not in session:
        session["csrf"] = secrets.token_urlsafe(32)
    return session["csrf"]


@bp.app_context_processor
def template_helpers():
    return {"csrf_token": csrf_token}


def check_csrf():
    token = session.get("csrf", "")
    if not token or not hmac.compare_digest(token, request.form.get("csrf", "")):
        abort(403)


def client_key(scope):
    """Hash the connection address; do not trust arbitrary forwarded headers."""
    key = current_app.secret_key.encode()
    address = request.remote_addr or "unknown"
    return hmac.new(key, f"{scope}:{address}".encode(), hashlib.sha256).hexdigest()


@bp.before_app_request
def load_administrator():
    g.administrator = None
    if session.get("administrator_id"):
        user = get_db().execute(
            "SELECT * FROM administrators WHERE id = %s",
            (session["administrator_id"],),
        ).fetchone()
        if user and user["session_version"] == session.get("session_version"):
            g.administrator = user
        else:
            session.clear()


def required(view):
    @wraps(view)
    def wrapped(*args, **kwargs):
        if not g.administrator:
            return redirect(url_for("auth.login"))
        if g.administrator["must_change_password"]:
            return redirect(url_for("auth.password"))
        return view(*args, **kwargs)

    return wrapped


@bp.route("/login", methods=["GET", "POST"])
def login():
    if g.administrator:
        return redirect(url_for("auth.password" if g.administrator["must_change_password"] else "admin.index"))
    error = ""
    if request.method == "POST":
        check_csrf()
        connection = get_db()
        key = client_key("login")
        with connection.transaction():
            connection.execute("DELETE FROM login_attempts WHERE expires_at <= now()")
            attempts = connection.execute(
                "INSERT INTO login_attempts VALUES (%s, 1, now() + interval '10 minutes') "
                "ON CONFLICT (client_key) DO UPDATE SET "
                "attempts = least(login_attempts.attempts + 1, 1000) "
                "RETURNING attempts",
                (key,),
            ).fetchone()["attempts"]
        if attempts > 12:
            return render_template("login.html", error="Too many attempts. Try again later."), 429
        username = request.form.get("username", "").strip().lower()
        password = request.form.get("password", "")
        user = connection.execute(
            "SELECT * FROM administrators WHERE username = %s", (username,)
        ).fetchone()
        if user and len(password) <= 256 and check_password_hash(user["password_hash"], password):
            session.clear()
            session["administrator_id"] = user["id"]
            session["session_version"] = user["session_version"]
            session.permanent = True
            return redirect(url_for("auth.password" if user["must_change_password"] else "admin.index"))
        error = "Invalid username or password."
    return render_template("login.html", error=error)


@bp.route("/account/password", methods=["GET", "POST"])
def password():
    if not g.administrator:
        return redirect(url_for("auth.login"))
    error = ""
    if request.method == "POST":
        check_csrf()
        current = request.form.get("current", "")
        new = request.form.get("password", "")
        confirm = request.form.get("confirm", "")
        if not 10 <= len(new) <= 256 or new != confirm or current == new:
            error = "Choose a different password of at least 10 characters and confirm it."
        elif len(current) > 256 or not check_password_hash(g.administrator["password_hash"], current):
            error = "Current password is incorrect."
        else:
            connection = get_db()
            with connection.transaction():
                row = connection.execute(
                    "UPDATE administrators SET password_hash = %s, "
                    "must_change_password = false, session_version = session_version + 1 "
                    "WHERE id = %s AND session_version = %s RETURNING session_version",
                    (generate_password_hash(new), g.administrator["id"], g.administrator["session_version"]),
                ).fetchone()
                if not row:
                    abort(409)
            session.clear()
            session["administrator_id"] = g.administrator["id"]
            session["session_version"] = row["session_version"]
            session.permanent = True
            return redirect(url_for("admin.index"))
    return render_template("password.html", error=error)


@bp.post("/logout")
def logout():
    check_csrf()
    session.clear()
    return redirect(url_for("auth.login"))
