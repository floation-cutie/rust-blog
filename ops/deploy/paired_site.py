"""Run a verified app/content pair behind the existing private Caddy configuration."""

from dataclasses import dataclass
from functools import partial
from http.client import HTTPSConnection
import os
from pathlib import Path
import ssl
import subprocess
import time

from ops.deploy.probes import catalog, check_routes
from ops.deploy.release import COMPOSE, Site, docker, local_ca
from ops.smoke import check_server


@dataclass
class PairedSite(Site):
    tool: Path

    @property
    def root(self):
        return self.state / "content"

    def compose(self, image, *args, icp_number="", **kwargs):
        env = dict(os.environ, BLOG_IMAGE=image, BLOG_HTTPS_PORT=str(self.port),
                   BLOG_POST_ROOT=str(self.root), BLOG_ICP_NUMBER=icp_number)
        return docker("compose", "-f", COMPOSE, "-f", COMPOSE.with_name("compose.posts.yaml"),
                      "-p", self.project, *args, env=env, **kwargs)

    def process(self, image):
        container = self.compose(image, "ps", "-q", "blog")
        if not container:
            raise RuntimeError("No running reader")
        fields = "{{.Id}} {{.State.Pid}} {{.State.StartedAt}}"
        return docker("inspect", "--format", fields, container)

    def loaded(self, release):
        # Reach the backend only from Caddy's internal network. The HTTPS
        # listener must still return 404 for /metrics.
        try:
            metrics = self.compose(release.image, "exec", "-T", "caddy", "wget", "-T", "2",
                                   "-qO-", "http://blog:8080/metrics",
                                   stderr=subprocess.PIPE, timeout=4)
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            return False
        return f'blog_content_info{{digest="{release.content}"}} 1' in metrics.splitlines()

    def running(self, release):
        if not self.loaded(release):
            return False
        try:
            self.verify_image(release.image)
        except RuntimeError:
            return False
        return True

    def validate(self, release):
        self.posts = catalog(self.tool, self.root, release.content)

    def prepare(self, release, previous):
        if not previous and self.compose(release.image, "ps", "-aq"):
            raise RuntimeError("Refusing to adopt an unrecorded project")
        if previous:
            self.verify_image(previous.image)
        if release.same_process(previous):
            self.before = self.process(previous.image)
        elif not previous or previous.image != release.image:
            self.pull(release.image)

    def pull(self, image):
        docker("pull", "--platform", "linux/amd64", image, timeout=180)
        self.compose(image, "pull", "--policy", "missing", "caddy", timeout=120)

    def connection(self, image):
        ca = local_ca(partial(self.compose, image))
        return HTTPSConnection("localhost", self.port, timeout=3,
                               context=ssl.create_default_context(cadata=ca))

    def apply(self, release, previous):
        hot = release.same_process(previous)
        if not hot:
            self.compose(release.image, "up", "-d", "--pull", "never",
                         icp_number=release.filing, timeout=60)
        deadline = time.monotonic() + 15
        while not self.loaded(release):
            if time.monotonic() >= deadline:
                raise RuntimeError("Timed out waiting for the in-memory content digest")
            time.sleep(0.2)
        self.verify_image(release.image)
        connection = self.connection(release.image)
        origin = f"https://localhost:{self.port}"
        check_server(connection, origin, behind_proxy=True, icp_number=release.filing)
        old = catalog(self.tool, self.root, previous.content) if previous else []
        check_routes(connection, origin, self.root / "releases" / release.content, self.posts, old)
        if not self.running(release):
            raise RuntimeError("Release changed during verification")
        if hot and self.before != self.process(release.image):
            raise RuntimeError("Reader restarted during content update")

    def pause(self, release):
        self.compose(release.image, "stop", "blog", timeout=30)

    def stop(self, release):
        self.compose(release.image, "down", timeout=60)
