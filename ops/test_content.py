"""Exercise the candidate archive with the native server and no image build."""

from http.client import HTTPConnection
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from ops.deploy.content import TOOL, current_bundle
from ops.deploy.probes import catalog, check_routes
from ops.smoke import check_server


def main():
    commit, archive, digest = current_bundle()
    origin = "https://notes.example.org"
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        subprocess.run([TOOL, "stage", archive, digest, commit, root], check=True)
        (root / "current").symlink_to(f"releases/{digest}")
        env = {key: value for key, value in os.environ.items() if not key.startswith("BLOG_")}
        env.update(BLOG_CONTENT_ROOT=tmp, BLOG_PUBLIC_ORIGIN=origin,
                   BLOG_PORT="0", BLOG_CSS="bazel-bin/frontend/blog.css")
        # Let the OS assign a free loopback port. Keep request logs out of
        # a pipe that could fill and stall the server on larger catalogs.
        log = root / "server.log"
        with log.open("w") as output, subprocess.Popen(
            ["bazel-bin/crates/web-server/bin"], env=env, stdout=output,
        ) as server:
            try:
                deadline = time.monotonic() + 20
                while "\n" not in (ready := log.read_text()):
                    if server.poll() is not None or time.monotonic() > deadline:
                        raise RuntimeError("Could not start the blog")
                    time.sleep(0.05)
                address = json.loads(ready.splitlines()[0])["fields"]["listen_addr"]
                connection = HTTPConnection(address, timeout=5)
                check_server(connection, origin)
                check_routes(connection, origin, root / "releases" / digest,
                             catalog(TOOL, root, digest), [])
            finally:
                server.terminate()


if __name__ == "__main__":
    main()
