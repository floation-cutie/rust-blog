"""Check an immutable content mount, a hot edit and rollback in one container."""

import json
from pathlib import Path
import shutil
import tempfile
import time

from ops.smoke import check_server, get
from ops.test_image import ORIGIN, docker, running_image


POSTS = Path("bazel-bin/content/published_posts")
MARKER = b"<p>Mounted release test</p>"


def stage(release, edit=None):
    release.mkdir()
    release.chmod(0o755)
    for source in POSTS.iterdir():
        dest = release / source.name
        shutil.copyfile(source, dest)
        if source == edit:
            with dest.open("ab") as body:
                body.write(MARKER)
        dest.chmod(0o644)


def activate(root, digest):
    link = root / "next"
    link.symlink_to(f"releases/{digest}")
    link.replace(root / "current")


def check_release(connection, digest, path, edited):
    expected = f'blog_content_info{{digest="{digest}"}} 1'.encode()
    deadline = time.monotonic() + 10
    while expected not in get(connection, "/metrics", "text/plain"):
        if time.monotonic() >= deadline:
            raise RuntimeError(f"Timed out waiting for {digest}")
        time.sleep(0.1)
    if (MARKER in get(connection, path, "text/html")) != edited:
        raise RuntimeError(f"Wrong article body for {digest}")


def main():
    # Synthetic release IDs for the mount test. The host owns verification.
    original, updated = "a" * 64, "b" * 64
    article = min(POSTS.glob("*.html"))
    path = f"/posts/{article.stem}"
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        root.chmod(0o755)  # The server runs as uid 65532.
        releases = root / "releases"
        releases.mkdir()
        releases.chmod(0o755)
        stage(releases / original)
        stage(releases / updated, edit=article)
        activate(root, original)
        with running_image(
            "rust-blog:app-local",
            "--mount", f"type=bind,src={root},dst=/content,readonly",
            "--env", "BLOG_CONTENT_ROOT=/content",
        ) as (container, connection):
            check_server(connection, ORIGIN)
            mounts = json.loads(docker("inspect", "--format", "{{json .Mounts}}", container))
            if not any(m["Destination"] == "/content" and not m["RW"] for m in mounts):
                raise RuntimeError("Expected a read-only content mount")
            process = ("inspect", "--format", "{{.State.Pid}} {{.State.StartedAt}}", container)
            before = docker(*process)
            check_release(connection, original, path, False)
            activate(root, updated)
            check_release(connection, updated, path, True)
            activate(root, original)
            check_release(connection, original, path, False)
            if docker(*process) != before:
                raise RuntimeError("Server restarted during content switch")
            print("Read-only mount, article update and rollback passed in one process")


if __name__ == "__main__":
    main()
