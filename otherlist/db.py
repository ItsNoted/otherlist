"""PostgreSQL connections and repeatable schema migrations."""

import os
import secrets
from pathlib import Path

import psycopg
from flask import g
from psycopg.rows import dict_row
from werkzeug.security import generate_password_hash


def connect(autocommit=True):
    options = {"row_factory": dict_row, "autocommit": autocommit, "connect_timeout": 10}
    if os.environ.get("DATABASE_URL"):
        return psycopg.connect(os.environ["DATABASE_URL"], **options)
    return psycopg.connect(
        host=os.environ.get("POSTGRES_HOST", "localhost"),
        dbname=os.environ.get("POSTGRES_DB", "otherlist"),
        user=os.environ.get("POSTGRES_USER", "otherlist"),
        password=os.environ.get("POSTGRES_PASSWORD", "otherlist-local-db-password"),
        **options,
    )


def get_db():
    if "db" not in g:
        g.db = connect()
    return g.db


def close_db(_error=None):
    connection = g.pop("db", None)
    if connection is not None:
        connection.close()


def initialize():
    """Run migrations atomically, then initialize the administrator once."""
    with connect(autocommit=False) as connection:
        connection.execute("SELECT pg_advisory_xact_lock(82401082)")
        connection.execute(
            "CREATE TABLE IF NOT EXISTS schema_migrations "
            "(name TEXT PRIMARY KEY, applied_at TIMESTAMPTZ DEFAULT now())"
        )
        directory = Path(__file__).resolve().parent.parent / "migrations"
        for path in sorted(directory.glob("*.sql")):
            exists = connection.execute(
                "SELECT 1 FROM schema_migrations WHERE name = %s", (path.name,)
            ).fetchone()
            if not exists:
                connection.execute(path.read_text(encoding="utf-8"))
                connection.execute(
                    "INSERT INTO schema_migrations(name) VALUES (%s)", (path.name,)
                )

        connection.execute(
            "INSERT INTO settings(key, value) VALUES ('secret', %s) "
            "ON CONFLICT DO NOTHING",
            (secrets.token_hex(32),),
        )
        administrator = connection.execute(
            "SELECT id FROM administrators WHERE username = 'otherlist'"
        ).fetchone()
        if not administrator:
            password = os.environ.get("OTHERLIST_INITIAL_PASSWORD", "otherlist")
            if password != "otherlist" and not 10 <= len(password) <= 256:
                raise ValueError("Initial password must contain 10 to 256 characters.")
            connection.execute(
                "INSERT INTO administrators(username, password_hash) "
                "VALUES ('otherlist', %s)",
                (generate_password_hash(password),),
            )
        return connection.execute(
            "SELECT value FROM settings WHERE key = 'secret'"
        ).fetchone()["value"]
