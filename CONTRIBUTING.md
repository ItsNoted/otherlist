# Contributing

Use a feature branch and keep changes focused. Follow standard Python formatting and keep templates, stylesheets and scripts separate.

## Before opening a pull request

1. Run `pytest` against a dedicated PostgreSQL test database.
2. Run `python -m compileall -q otherlist tests wsgi.py`.
3. Run `node --check` for changed JavaScript.
4. Test changed pages on narrow and wide screens.
5. Add a new numbered SQL migration for database changes. Do not edit applied migrations.

Never commit passwords, database exports or production configuration. Include a description of the behavior changed, the tests run and any deployment implications in your pull request.
