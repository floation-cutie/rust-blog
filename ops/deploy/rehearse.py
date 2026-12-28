"""Exercise the real Bazel push and Docker rollback paths without cloud access."""

from contextlib import ExitStack
from functools import partial
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import uuid

from ops.deploy.domain import verify_domain
from ops.deploy.poll import resolve
from ops.deploy.release import COMPOSE, ReleaseRejected, Site, docker, local_ca


REGISTRY = "registry:3@sha256:b16f50434f3fc0f545c4b340b166b0d80f229c027859729bff1407396d006586"


def registry(stack):
    server = docker("run", "-d", "-p", "127.0.0.1::5000", REGISTRY)
    stack.callback(docker, "rm", "-fv", server)
    address = docker("port", server, "5000/tcp")
    if sys.platform == "darwin":
        # Bazel uses Mac loopback. Docker Desktop pulls via the Linux VM's
        # loopback, so serve the same temporary registry volume there too.
        peer = docker("run", "-d", "--network", "host", "--volumes-from", server,
                      "-e", f"REGISTRY_HTTP_ADDR={address}",
                      "-e", "REGISTRY_HTTP_DEBUG_ADDR=127.0.0.1:0", REGISTRY)
        stack.callback(docker, "rm", "-f", peer)
    return address


def push_images(stack, repo, bazel):
    digest = Path("bazel-bin/crates/web-server/image.json.sha256").read_text().strip()
    # Use the same two-step launcher as the credentialed workflow.
    with tempfile.TemporaryDirectory() as tmp:
        push = Path(tmp) / "push"
        subprocess.run([*bazel, "run", "--config=image", f"--script_path={push}",
                        "//crates/web-server:image_push"], check=True)
        subprocess.run([push, "--repository", repo, "--tag", "candidate"], check=True)
    good = f"{repo}@{digest}"
    candidate = resolve(repo, "candidate")
    stack.callback(docker, "image", "rm", candidate)
    if candidate != good:
        raise AssertionError("The pulled tag differs from the Bazel digest")
    docker("pull", "--platform", "linux/amd64", good)

    # Break startup without editing the workspace or the working image.
    source = docker("create", "--platform", "linux/amd64", good)
    tag = f"{repo}:missing-content"
    try:
        docker("commit", "--change", "ENV BLOG_CONTENT_DIR=/missing", source, tag)
    finally:
        docker("rm", source)
    stack.callback(docker, "image", "rm", tag)
    docker("push", tag)
    bad = docker("image", "inspect", "-f", "{{index .RepoDigests 0}}", tag)
    return good, bad


def reject(site, bad):
    try:
        site.deploy(bad)
    except ReleaseRejected as error:
        print(f"Rejected broken image as expected: {error}")
    else:
        raise AssertionError("Accepted an image without its catalog")


def rehearse_domain(project, image, filing):
    # Apply both overlays in a fresh project. Never run the production overlay alone.
    env = dict(os.environ, BLOG_IMAGE=image, BLOG_ICP_NUMBER=filing, BLOG_PUBLISH_IP="127.0.0.1")
    compose = partial(docker, "compose", "-p", project + "-domain", "-f", COMPOSE,
                      "-f", COMPOSE.with_name("compose.production.yaml"),
                      "-f", COMPOSE.with_name("compose.rehearsal.yaml"), env=env)
    services = json.loads(compose("config", "--format", "json"))["services"]
    ports = services["caddy"]["ports"]
    if (services["blog"].get("ports") or sorted(p["target"] for p in ports) != [80, 443]
            or any(p.get("host_ip") != "127.0.0.1" or p.get("published") for p in ports)):
        raise RuntimeError("Rehearsal requires ephemeral loopback ports")
    mounts = {v["target"]: v["source"] for v in services["caddy"]["volumes"]}
    if Path(mounts["/etc/caddy/Caddyfile"]).name != "Caddyfile.rehearsal":
        raise RuntimeError("Rehearsal requires the local certificate configuration")

    def port(target):
        binding = compose("port", "caddy", str(target))
        host, number = binding.rsplit(":", 1)
        if host != "127.0.0.1":
            raise RuntimeError(f"Unexpected rehearsal address {binding}")
        return int(number)

    try:
        compose("up", "-d", "--pull", "never")
        verify_domain(filing, http_port=port(80), https_port=port(443), ca=local_ca(compose))
    finally:
        compose("down", "-v")


def main(bazel):
    project = f"blog-test-{uuid.uuid4().hex[:12]}"
    with tempfile.TemporaryDirectory() as state, ExitStack() as stack:
        repo = f"{registry(stack)}/test/{project}"
        good, bad = push_images(stack, repo, bazel)
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        site = Site(project, port, Path(state))
        stack.callback(site.compose, good, "down", "-v")
        record = site.state / "releases"

        reject(site, bad)
        if record.exists() or site.compose(good, "ps", "-aq"):
            raise AssertionError("A failed first deployment must leave the site offline")

        filing = "测试ICP备00000000号-1"
        site.deploy(good)
        site.deploy(good, filing)
        if record.read_text().splitlines() != [f"{good}\t{filing}", good]:
            raise AssertionError("Changing only the filing must preserve the previous release")
        before = site.compose(good, "ps", "-q", "blog")
        reject(site, bad)
        if before == site.compose(good, "ps", "-q", "blog"):
            raise AssertionError("The replacement never ran")
        if record.read_text().splitlines() != [f"{good}\t{filing}", good]:
            raise AssertionError("Rollback lost the last working digest or filing number")
        site.verify_image(good)
        print(f"First-release failure and recovery to {good} passed")
        rehearse_domain(project, good, filing)


if __name__ == "__main__":
    main(sys.argv[1:])
