"""Check an immutable content mount, a hot edit and rollback in one container."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from ops.deploy.content import COMPILED, current_bundle, pack
from ops.smoke import check_server, get
from ops.test_image import ORIGIN, docker, running_image


TOOL = Path("bazel-bin/crates/content-bundle/bundle-tool")
MARKER = b"<p>Mounted release test</p>"


def stage(root, compiled, commit):
    archive = root.parent / f"{commit}.tar"
    digest = pack(TOOL, compiled, commit, archive)
    subprocess.run([TOOL, "stage", archive, digest, commit, root], check=True)
    return digest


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
    article = min(COMPILED.glob("*.html"))
    path = f"/posts/{article.stem}"
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve() / "mount"
        root.mkdir()
        root.chmod(0o755)  # The server runs as uid 65532.
        edited = root.parent / "edited"
        edited.mkdir()
        for source in COMPILED.iterdir():
            shutil.copyfile(source, edited / source.name)
        with (edited / article.name).open("ab") as body:
            body.write(MARKER)
        # CI mounts the exact release archive. Local image tests also work
        # on an uncommitted checkout by generating a disposable fixture.
        if os.environ.get("TEST_RELEASE_BUNDLE") == "1":
            commit, archive, original = current_bundle()
            subprocess.run([TOOL, "stage", archive, original, commit, root], check=True)
        else:
            original = stage(root, COMPILED, "a" * 40)
        updated = stage(root, edited, "b" * 40)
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
