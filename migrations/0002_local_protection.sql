-- Preserve existing forms and responses.
ALTER TABLE forms
    ADD COLUMN altcha_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN honeypot_enabled BOOLEAN NOT NULL DEFAULT TRUE;
