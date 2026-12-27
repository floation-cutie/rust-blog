# Local PostgreSQL

The blog serves its article snapshot independently of PostgreSQL. To try the
optional runtime database with Docker, run these commands from the repository root.

```sh
docker compose -f ops/dev-compose.yaml up -d --wait
docker compose -f ops/dev-compose.yaml exec postgres psql -U blog -d blog
```

The development service uses local-only credentials and listens on
`127.0.0.1:5432`. Stop it with `docker compose -f ops/dev-compose.yaml down`.
The named volume retains the development database.

`make db-test` starts its own disposable PostgreSQL 17 container on a random
port. It applies the SQLx migration twice and exercises independent per-post
counters. Page requests do not write these counters in Stage 1a.
