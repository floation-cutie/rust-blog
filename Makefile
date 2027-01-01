.PHONY: help new publish dev preview fix check build build-local fbuild repin drafts-install hooks-install browser-install e2e db-test loadtest content-bundle content-test app-image app-image-test image image-test deploy deploy-test posts-test

BAZEL ?= bazel
CARGO ?= cargo
TYPOS ?= typos
TAPLO ?= taplo
BAZEL_CMD = $(BAZEL) $(if $(BAZEL_OUTPUT_USER_ROOT),--output_user_root="$(BAZEL_OUTPUT_USER_ROOT)")

help:
	@printf "Available targets:\n"
	@printf "  make new SLUG=x     Create a private draft in the ignored content/drafts/ directory.\n"
	@printf "  make publish SLUG=x Prepare a validated post for Git review.\n"
	@printf "  make dev            Preview published posts on 127.0.0.1:8081.\n"
	@printf "  make preview SLUG=x Preview one private draft on loopback.\n"
	@printf "  make fix            Auto-fix formatting and safe style issues.\n"
	@printf "  make check          Run read-only local validation.\n"
	@printf "  make build          Run Bazel build and tests with --config=ci.\n"
	@printf "  make build-local    Run Bazel build and tests with --config=dev.\n"
	@printf "  make fbuild         Run fix, check, then build.\n"
	@printf "  make repin          Update crate_universe lockfile.\n"
	@printf "  make drafts-install Protect commits and pushes from accidental draft uploads.\n"
	@printf "  make hooks-install  Install pre-commit and pre-push hooks.\n"
	@printf "  make browser-install Install the Chromium shell for Playwright.\n"
	@printf "  make e2e            Test the reading flow in Chromium.\n"
	@printf "  make db-test        Test PostgreSQL migrations with Docker.\n"
	@printf "  make loadtest       Run the 30-second local Goose smoke test.\n"
	@printf "  make content-bundle Build and verify the committed posts without an image.\n"
	@printf "  make content-test   Stage the bundle and check reader routes without Docker.\n"
	@printf "  make posts-test     Rehearse mounted releases and recovery behind local Caddy.\n"
	@printf "  make app-image      Build the Linux/amd64 server and CSS without posts.\n"
	@printf "  make app-image-test Test the read-only content mount, hot edit and rollback.\n"
	@printf "  make image          Build the bundled Linux/amd64 release and its digest.\n"
	@printf "  make image-test     Load the image in Docker and test the standalone server.\n"
	@printf "  make deploy         Deploy BLOG_IMAGE by digest on private localhost HTTPS.\n"
	@printf "  make deploy-test    Rehearse publishing and rollback on loopback.\n"

new publish:
	$(BAZEL_CMD) build --config=dev //crates/tooling/blog:bin
	@bazel-bin/crates/tooling/blog/bin $@

dev preview:
	$(BAZEL_CMD) build --config=dev //crates/tooling/blog:bin //frontend:compile_style
	@bazel-bin/crates/tooling/blog/bin $@

fix:
	$(CARGO) fmt --all
	@.ci/hooks/buildifier-pre-commit.sh
	@.ci/hooks/taplo-pre-commit.sh
	$(TYPOS) --write-changes

check:
	python3 -B .ci/hooks/drafts.py
	python3 -B -m unittest discover -s .ci/hooks
	python3 -B -m unittest discover -s ops/deploy
	$(CARGO) fmt --all --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings
	$(CARGO) deny check bans licenses advisories
	$(TYPOS)
	@.ci/hooks/buildifier-pre-push.sh
	@.ci/hooks/taplo-pre-push.sh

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
	CARGO_BAZEL_REPIN=1 $(BAZEL_CMD) mod show_repo @blog_crates > /dev/null

drafts-install:
	python3 -B .ci/hooks/drafts.py install

hooks-install: drafts-install
	pre-commit install -c .pre-commit-config.yaml --hook-type pre-commit
	pre-commit install -c .pre-push-config.yaml --hook-type pre-push

browser-install:
	PLAYWRIGHT_SKIP_BROWSER_GC=1 $(BAZEL_CMD) run //e2e:cli -- install --only-shell chromium

e2e:
	$(BAZEL_CMD) test --nocache_test_results --test_output=errors --test_env=HOME --test_env=PLAYWRIGHT_BROWSERS_PATH //e2e:playwright

db-test:
	DOCKER_HOST="$${DOCKER_HOST:-$$(docker context inspect --format '{{.Endpoints.docker.Host}}')}" \
	$(BAZEL_CMD) test --nocache_test_results --test_output=errors --test_env=DOCKER_HOST --test_arg=--ignored //crates/adapters/postgres:integration_tests

loadtest:
	$(BAZEL_CMD) run //crates/loadtest:goose_bin -- "$(CURDIR)/loadtest.html"

content-bundle:
	python3 -B -m ops.deploy.content $(BAZEL_CMD)

content-test: content-bundle
	$(BAZEL_CMD) build //crates/web-server:bin //frontend:compile_style
	python3 -B -m ops.test_content

posts-test: app-image
	docker load --input bazel-bin/crates/web-server/app_image_archive/tarball.tar
	$(BAZEL_CMD) build //crates/content-bundle:bin //crates/content-build:bin
	python3 -B -m ops.deploy.rehearse_posts

app-image:
	$(BAZEL_CMD) build --config=image --output_groups=+tarball \
		//crates/web-server:app_image //crates/web-server:app_image.digest //crates/web-server:app_image_archive

app-image-test: app-image
	@posts=$$($(BAZEL_CMD) cquery --config=image 'filter("^//content[:/]", deps(//crates/web-server:app_image))' --output=label) || exit 1; \
		if [ -n "$$posts" ]; then echo "Unexpected posts in app_image dependencies: $$posts"; exit 1; fi
	$(BAZEL_CMD) build --config=image //content:published //crates/content-bundle:host_tool
	docker load --input bazel-bin/crates/web-server/app_image_archive/tarball.tar
	python3 -B -m ops.test_app_image

image:
	$(BAZEL_CMD) build --config=image --output_groups=+tarball \
		//crates/web-server:image //crates/web-server:image.digest //crates/web-server:image_archive

image-test: image
	docker load --input bazel-bin/crates/web-server/image_archive/tarball.tar
	python3 -B -m ops.test_image

deploy:
	python3 -B -m ops.deploy.release

deploy-test: image-test app-image-test
	python3 -B -m ops.deploy.rehearse $(BAZEL_CMD)
