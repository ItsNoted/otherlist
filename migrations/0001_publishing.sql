CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE administrators (
    id BIGSERIAL PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    must_change_password BOOLEAN NOT NULL DEFAULT TRUE,
    session_version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE forms (
    id BIGSERIAL PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    kind TEXT NOT NULL CHECK (kind IN ('poll', 'survey')),
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    questions JSONB NOT NULL CHECK (jsonb_typeof(questions) = 'array'),
    status TEXT NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft', 'open', 'closed')),
    visibility TEXT NOT NULL DEFAULT 'after'
        CHECK (visibility IN ('public', 'after', 'private')),
    prevent_duplicates BOOLEAN NOT NULL DEFAULT TRUE,
    closes_at TIMESTAMPTZ,
    revision INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE responses (
    id BIGSERIAL PRIMARY KEY,
    form_id BIGINT NOT NULL REFERENCES forms(id) ON DELETE CASCADE,
    answers JSONB NOT NULL CHECK (jsonb_typeof(answers) = 'object'),
    nonce TEXT NOT NULL,
    voter_key TEXT,
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (form_id, nonce),
    UNIQUE (form_id, voter_key)
);

CREATE INDEX responses_form_id_idx ON responses(form_id, submitted_at);

CREATE TABLE login_attempts (
    client_key TEXT PRIMARY KEY,
    attempts INTEGER NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL
);
