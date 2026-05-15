# Rust Blog Review Instructions

This repository is a Bazel-managed Rust monorepo for a personal technical blog.
`SPEC.md` and `SPEC.zh-CN.md` are the source of truth for product direction,
architecture, stages, and deployment constraints.

Review priorities:

- Preserve the hexagonal layering: `domain` stays pure, `ports` defines traits,
  `application` orchestrates, and `adapters/*` performs I/O.
- Keep Cargo and Bazel build graphs consistent when adding crates, dependencies,
  binaries, or tests.
- Prefer small, stage-aligned changes over broad refactors.
- Do not suggest React, Vue, Svelte, or Yew. The planned frontend direction is
  askama + HTMX + Tailwind CSS.
- Treat Stage 1a as localhost-first. Do not introduce `rules_oci`, deploy
  scripts, or cloud-specific runtime assumptions before Stage 1b.
- Avoid adding governance, release, SBOM, multi-arch, or supply-chain machinery
  unless `SPEC.md` explicitly moves that work into scope.
- For Rust code, prefer clear ownership boundaries, explicit types at public
  APIs, `rustfmt`, and clippy-clean code with warnings denied.
- For tooling changes, verify the local command path in `Makefile` and the
  corresponding GitHub Actions workflow stay aligned.
- For comments, use Giscus as planned. Do not reintroduce a self-hosted comments
  backend unless the spec changes.
- For search, the planned first implementation is in-process `tantivy`; service
  extraction is a Stage 3 learning exercise.
