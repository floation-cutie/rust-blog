"""Receive a private deployment request on a dedicated host checkout."""

import fcntl
import os
from pathlib import Path
import re
import subprocess


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def require_current(revision):
    # Check again after pulling the image, before touching the running services.
    remote = git("ls-remote", "--exit-code", "origin", "refs/heads/master")
    if remote.split()[0] != revision or git("rev-parse", "HEAD") != revision:
        raise RuntimeError("Deployment superseded while pulling the image")


def receive(revision, image, config):
    repo = (config / "repository").read_text().strip()
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError("Expected a full commit SHA")
    if not repo or not re.fullmatch(re.escape(repo) + r"@sha256:[0-9a-f]{64}", image):
        raise ValueError("Expected a digest from the configured private repository")

    with (config / "receive.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if git("branch", "--show-current") != "master" or git("status", "--porcelain"):
            raise RuntimeError("Expected a clean deployment checkout on master")
        git("fetch", "--no-tags", "origin", "refs/heads/master")
        if git("rev-parse", "FETCH_HEAD") != revision:
            raise RuntimeError("Deployment superseded before checkout")
        git("merge", "--ff-only", revision)
        if git("rev-parse", "HEAD") != revision:
            raise RuntimeError("Host checkout differs from the published commit")

        filing = config / "icp-number"
        env = dict(os.environ, BLOG_RELEASE_SHA=revision, BLOG_IMAGE=image,
                   BLOG_ICP_NUMBER=filing.read_text().strip() if filing.exists() else "")
        # Start the release command from the newly verified checkout.
        subprocess.run(["make", "deploy"], env=env, check=True)


if __name__ == "__main__":
    receive(input(), input(), Path.home() / ".config/rust-blog")
