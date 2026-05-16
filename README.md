# Rust Blog

Personal Rust technical blog for mainland China developer readers.

The project is a Bazel-managed Rust monorepo used to learn axum, rules_rust,
Rust web patterns, and microservice-ready boundaries. The current milestone is
Stage 0: repository scaffold and validation gates.

## Quickstart

```sh
make hooks-install
make fbuild
```

Stage 1a will add the local web server:

```sh
bazel run //crates/web-server:bin
```

## Layout

- `crates/domain`: pure domain types.
- `crates/ports`: application-facing traits.
- `crates/application`: orchestration layer.
- `crates/adapters/*`: infrastructure adapters.
- `crates/web-api`: HTTP adapter shell.
- `crates/web-server`: monolith entry point.
- `content/drafts` and `content/posts`: markdown source split.

See `SPEC.md` and `SPEC.zh-CN.md` for the locked product and technical plan.
See `specs/` for learning notes, architecture specs, tooling references, and
usage docs.
