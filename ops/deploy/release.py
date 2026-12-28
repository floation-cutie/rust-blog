"""Apply a digest to the private Compose project and recover on failure."""

from dataclasses import dataclass
import fcntl
from http.client import HTTPSConnection
import os
from pathlib import Path
import re
import signal
import ssl
import subprocess
import sys
import time

from ops.smoke import check_server


COMPOSE = Path(__file__).with_name("compose.yaml")
ROOT_CA = "/data/caddy/pki/authorities/local/root.crt"


class ReleaseRejected(RuntimeError):
    """The candidate failed, but the previous state was restored successfully."""


def docker(*args, **kwargs):
    return subprocess.check_output(["docker", *args], text=True, **kwargs).strip()


@dataclass
class Site:
    project: str
    port: int
    state: Path

    def compose(self, image, *args, **kwargs):
        env = dict(os.environ, BLOG_IMAGE=image, BLOG_HTTPS_PORT=str(self.port))
        return docker("compose", "-f", COMPOSE, "-p", self.project, *args, env=env, **kwargs)

    def verify_image(self, image):
        container = self.compose(image, "ps", "-q", "blog")
        expected = docker("image", "inspect", "-f", "{{.Id}}", image)
        fields = "{{.Config.Image}} {{.Image}} {{.State.Running}}"
        actual = container and docker("inspect", "-f", fields, container)
        if actual != f"{image} {expected} true":
            raise RuntimeError(f"Expected a running blog from {image}")

    def start(self, image):
        self.compose(image, "up", "-d", "--pull", "never")
        self.verify_image(image)
        # Caddy creates its local CA on first boot. Trust it only for this request set.
        deadline = time.monotonic() + 10
        while True:
            try:
                ca = self.compose(image, "exec", "-T", "caddy", "cat", ROOT_CA,
                                  stderr=subprocess.PIPE)
                break
            except subprocess.CalledProcessError:
                if time.monotonic() >= deadline:
                    raise
                time.sleep(0.3)
        tls = ssl.create_default_context(cadata=ca)
        check_server(HTTPSConnection("localhost", self.port, timeout=3, context=tls),
                     f"https://localhost:{self.port}", behind_proxy=True)
        self.verify_image(image)

    def deploy(self, image):
        if not re.fullmatch(r"[a-z0-9.-]+(:[0-9]+)?/[a-z0-9_./-]+@sha256:[0-9a-f]{64}", image):
            raise ValueError("Set BLOG_IMAGE to registry/organization/image@sha256:<64 hex digits>")
        self.state.mkdir(parents=True, exist_ok=True)
        with (self.state / "lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.replace(image)

    def replace(self, image):
        record = self.state / "releases"
        history = record.read_text().splitlines() if record.exists() else []
        if history:
            # Ensure rollback will work even if the registry becomes unreachable.
            docker("image", "inspect", history[0])
        elif self.compose(image, "ps", "-aq"):
            raise RuntimeError("Existing project has no release record. Check the state directory.")

        docker("pull", "--platform", "linux/amd64", image)
        self.compose(image, "pull", "--policy", "missing", "caddy")
        try:
            self.start(image)
            if history[:1] != [image]:
                pending = record.with_suffix(".tmp")
                pending.write_text("\n".join([image, *history[:1]]) + "\n")
                pending.replace(record)
        except (Exception, KeyboardInterrupt) as error:
            if history:
                self.start(history[0])
                print(f"Rollback verified for {history[0]}", file=sys.stderr)
            else:
                self.compose(image, "down")
                print("First release failed. Site offline.", file=sys.stderr)
            raise ReleaseRejected(f"Rejected {image}: {error}") from error
        print(f"Verified {image} on https://localhost:{self.port}")


if __name__ == "__main__":
    # A normal termination request during replacement should also trigger recovery.
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    state = Path(os.getenv("XDG_STATE_HOME") or Path.home() / ".local/state")
    Site("rust-blog-private", 8443, state / "rust-blog-private").deploy(os.getenv("BLOG_IMAGE", ""))
