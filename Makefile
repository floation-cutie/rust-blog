.PHONY: help fix check build build-local fbuild repin hooks-install e2e loadtest image deploy

BAZEL ?= bazel
CARGO ?= cargo
TYPOS ?= typos
TAPLO ?= taplo
BAZEL_OUTPUT_USER_ROOT ?= $(CURDIR)/.cache/bazel-out
BAZEL_CMD = $(BAZEL) --batch --output_user_root="$(BAZEL_OUTPUT_USER_ROOT)"

help:
	@printf "Available targets:\n"
	@printf "  make fix            Auto-fix formatting and safe style issues.\n"
	@printf "  make check          Run read-only local validation.\n"
	@printf "  make build          Run Bazel build and tests with --config=ci.\n"
	@printf "  make build-local    Run Bazel build and tests with --config=dev.\n"
	@printf "  make fbuild         Run fix, check, then build.\n"
	@printf "  make repin          Update crate_universe lockfile.\n"
	@printf "  make hooks-install  Install pre-commit and pre-push hooks.\n"

fix:
	$(CARGO) fmt --all
	@.ci/hooks/buildifier-pre-commit.sh
	@if command -v "$(TAPLO)" >/dev/null 2>&1; then "$(TAPLO)" fmt; else echo "WARN: taplo not found; skipping TOML format"; fi
	$(TYPOS) --write-changes

check:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings
	$(CARGO) deny check bans licenses advisories
	$(TYPOS)
	@.ci/hooks/buildifier-pre-push.sh
	@if command -v "$(TAPLO)" >/dev/null 2>&1; then "$(TAPLO)" fmt --check; else echo "WARN: taplo not found; skipping TOML format check"; fi

build:
	$(BAZEL_CMD) build --config=ci //...
	$(BAZEL_CMD) test --config=ci //...

build-local:
	$(BAZEL_CMD) build --config=dev //...
	$(BAZEL_CMD) test --config=dev //...

fbuild:
	$(MAKE) fix
	$(MAKE) check
	$(MAKE) build

repin:
	CARGO_BAZEL_REPIN=1 $(BAZEL_CMD) sync --enable_workspace --only=blog_crates

hooks-install:
	pre-commit install -c .pre-commit-config.yaml --hook-type pre-commit
	pre-commit install -c .pre-push-config.yaml --hook-type pre-push

e2e:
	$(BAZEL_CMD) test //e2e:playwright

loadtest:
	$(BAZEL_CMD) run //crates/loadtest:goose_bin -- --report-file=loadtest.html

image:
	@echo "Stage 1b target: add rules_oci image targets before running make image."

deploy:
	@echo "Stage 1b target: add ops deploy scripts before running make deploy."
