"""Otherlist application factory."""

import os

from flask import Flask, request

from . import admin, auth, db, public


def create_app(test_config=None):
    app = Flask(__name__)
    app.config.from_mapping(
        SECRET_KEY=db.initialize(),
        MAX_CONTENT_LENGTH=256 * 1024,
        SESSION_COOKIE_HTTPONLY=True,
        SESSION_COOKIE_SAMESITE="Lax",
        SESSION_COOKIE_SECURE=os.environ.get("OTHERLIST_SECURE_COOKIES") == "1",
        TEMPLATES_AUTO_RELOAD=os.environ.get("OTHERLIST_DEV") == "1",
        PUBLIC_BASE_URL=os.environ.get("OTHERLIST_PUBLIC_URL", "").rstrip("/"),
    )
    if test_config:
        app.config.update(test_config)
    app.teardown_appcontext(db.close_db)
    app.register_blueprint(auth.bp)
    app.register_blueprint(admin.bp)
    app.register_blueprint(public.bp)

    @app.after_request
    def security_headers(response):
        embedded = request.endpoint in {"public.embed", "public.embed_results"}
        frame_ancestors = "*" if embedded else "'none'"
        response.headers["Content-Security-Policy"] = (
            "default-src 'self'; script-src 'self'; style-src 'self'; "
            "img-src 'self' data:; form-action 'self'; base-uri 'none'; "
            f"frame-ancestors {frame_ancestors}"
        )
        response.headers["X-Content-Type-Options"] = "nosniff"
        response.headers["Referrer-Policy"] = "no-referrer"
        if not embedded:
            response.headers["X-Frame-Options"] = "DENY"
        if request.endpoint != "static":
            response.headers["Cache-Control"] = "no-store"
        return response

    return app
