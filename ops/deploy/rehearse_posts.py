"""Exercise paired delivery with local archives and an isolated loopback project."""

from concurrent.futures import ThreadPoolExecutor
import hashlib
from io import BytesIO
import os
from pathlib import Path
import socket
import subprocess
import tempfile
from threading import Event
import time
import uuid
from zipfile import ZipFile

from ops.deploy.artifacts import stage_archive
from ops.deploy.paired_site import PairedSite
from ops.deploy.poll_posts import poll
from ops.deploy.probes import missing
from ops.deploy.receipts import Receipt
from ops.deploy.release import ReleaseRejected, docker
from ops.deploy.snapshots import Snapshots


IMAGE = "rust-blog:app-local"
POST = """---
slug: {slug}
title: "{title}"
date: 2026-07-01
tags: [{tags}]
summary: A temporary article for the local receiver.
---

Reading {title}.
"""


class LocalSite(PairedSite):
    failure = None

    def pull(self, image):
        # Never resolve the fixture in a registry.
        if image != IMAGE:
            raise ValueError("Expected the locally loaded reader")
        docker("image", "inspect", image)

    def apply(self, release, previous):
        if self.failure is ReleaseRejected:
            # Demand a title absent from the actual HTTPS response. Do this
            # only on the candidate, so the restored catalog must pass as-is.
            self.failure = None
            self.posts[0][1] += " (stale)"
        super().apply(release, previous)
        if self.failure is SystemExit:
            self.failure = None
            raise SystemExit("Interrupted before confirmation")


class LocalPublication:
    def __init__(self, directory, tool, compiler, version, title=None):
        self.sha = version * 40
        folder = directory / version
        folder.mkdir()
        (folder / "stable.md").write_text(POST.format(slug="stable", title="Stable", tags="rust"))
        if title:
            (folder / "trial.md").write_text(POST.format(
                slug="trial", title=title, tags="rust, trialtopic",
            ))
        subprocess.run([compiler, folder / "compiled", *folder.glob("*.md")], check=True)
        tar = folder / "content.tar"
        digest = subprocess.check_output([tool, "pack", folder / "compiled", self.sha, tar],
                                         text=True).strip()
        data = BytesIO()
        with ZipFile(data, "w") as archive:
            archive.write(tar, self.sha + ".tar")
        self.data = data.getvalue()
        self.pair = Receipt(self.sha, 1, 1, 2, "sha256:" + hashlib.sha256(self.data).hexdigest(),
                            IMAGE, digest, version in ("0", "1"))

    def master(self):
        return self.sha

    def receipt(self, revision, repository):
        return self.pair

    def stage(self, pair, tool, root):
        stage_archive(BytesIO(self.data), pair, tool, root)


def traffic(connection, stop):
    paths = ["/", "/posts/stable", "/tags", "/tags/rust", "/rss.xml", "/posts/trial"]
    count = 0
    try:
        while not stop.is_set():
            path = paths[count % len(paths)]
            connection.request("GET", path)
            response = connection.getresponse()
            body = response.read()
            allowed = (200, 404) if path == "/posts/trial" else (200,)
            if response.status not in allowed or not body or (b"Alpha" in body and b"Bravo" in body):
                raise RuntimeError(f"Inconsistent response for {path} ({response.status})")
            if path == "/posts/trial" and response.status == 200:
                for label in (b"Alpha", b"Bravo"):
                    if (b"<h1>" + label + b"</h1>" in body and b"Reading " + label not in body):
                        raise RuntimeError("Article mixes snapshots")
            count += 1
            stop.wait(0.01)
    finally:
        connection.close()
    return count


def rehearse(site, folder, compiler):
    def update(version, title=None, fail=None):
        actions = LocalPublication(folder, site.tool, compiler, version, title)
        site.failure = fail
        start = time.monotonic()
        try:
            poll(site, actions, folder)
        except (ReleaseRejected, SystemExit) as error:
            if not fail or not isinstance(error, fail):
                raise
            if fail is ReleaseRejected and "Home or tag index differs" not in str(error.__cause__):
                raise AssertionError("Expected a stale page to trigger rollback") from error
        else:
            if fail:
                raise AssertionError("Expected rejection")
        print(f"Version {version} completed in {time.monotonic()-start:.2f}s", flush=True)

    (folder / "repository").write_text("swr.cn-east-3.myhuaweicloud.com/example/unused")
    update("0", fail=ReleaseRejected)
    if site.compose(IMAGE, "ps", "-aq") or Snapshots(site).active:
        raise AssertionError("First failure did not leave the project offline")
    update("1")
    initial = site.process(IMAGE)
    stop = Event()
    with ThreadPoolExecutor(max_workers=1) as pool:
        reader = pool.submit(traffic, site.connection(IMAGE), stop)
        try:
            update("2", "Alpha")
            update("3", "Bravo")
            update("4")
            previous = Snapshots(site).active
            update("5", "Alpha", ReleaseRejected)
            if not site.running(previous):
                raise AssertionError("Failed to restore the in-memory snapshot")
            update("6", "Bravo", SystemExit)
            with site.locked():
                Snapshots(site).recover()
            connection = site.connection(IMAGE)
            for path in ("/posts/trial", "/tags/trialtopic"):
                missing(connection, path)
            if site.process(IMAGE) != initial or not site.running(previous):
                raise AssertionError("Reader restarted or retained an unconfirmed version")
        finally:
            stop.set()
        requests = reader.result()
        if requests < 10:
            raise AssertionError("Too little concurrent traffic")
        print(f"{requests} concurrent reads passed across edits, withdrawal, rollback and recovery")

    (folder / "icp-number").write_text("测试ICP备00000000号-1")
    update("7", "Alpha", ReleaseRejected)
    if Snapshots(site).active != previous or not site.running(previous):
        raise AssertionError("Filing rollback failed")


def main():
    with tempfile.TemporaryDirectory() as tmp, socket.socket() as sock:
        folder = Path(tmp).resolve()
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
        sock.close()
        site = LocalSite("posts-test-" + uuid.uuid4().hex[:12], port, folder / "private",
                         Path("bazel-bin/crates/content-bundle/bin"))
        mask = os.umask(0o077)
        try:
            site.compose(IMAGE, "pull", "--policy", "missing", "caddy")
            rehearse(site, folder, Path("bazel-bin/crates/content-build/bin"))
        finally:
            os.umask(mask)
            site.compose(IMAGE, "down", "-v")


if __name__ == "__main__":
    main()
