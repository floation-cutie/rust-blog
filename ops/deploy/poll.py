"""Update an existing loopback deployment from a successful master publication."""

import os
from pathlib import Path
import re
import signal

from ops.deploy.publication import master, published
from ops.deploy.release import ReleaseRejected, Site, docker


def resolve(repository, sha):
    # Use the digest of this pull, not a local tag or the first RepoDigests entry.
    output = docker("pull", "--platform", "linux/amd64", f"{repository}:{sha}", timeout=180)
    digests = re.findall(r"^Digest: (sha256:[0-9a-f]{64})$", output, re.MULTILINE)
    if len(digests) != 1:
        raise RuntimeError("Expected one registry digest for the published commit")
    return f"{repository}@{digests[0]}"


def poll(site):
    with site.locked():
        # Keep the manually verified registry and filing number. Never bootstrap
        # a new site or download deployment code in response to a commit.
        release = (site.state / "releases").read_text().splitlines()[0]
        current, _, filing = release.partition("\t")
        if not re.fullmatch(r"swr\.[a-z0-9-]+\.myhuaweicloud\.com/[a-z0-9_-]+/"
                            r"[a-z0-9._-]+@sha256:[a-f0-9]{64}", current):
            raise ValueError("Expected a verified private SWR release")
        sha = master()
        stamp = site.state / "poll-result"
        if stamp.exists():
            last = stamp.read_text().strip()
            if last == f"verified {sha} {current}":
                site.verify_image(current)
                print(f"Already deployed {sha}")
                return
            if last == f"rejected {sha} {current}":
                raise RuntimeError(f"Refusing to retry {sha} after verified rollback")
        if not published(sha):
            print(f"Waiting for a successful SWR publication for {sha}")
            return

        def check_tip():
            if master() != sha:
                raise RuntimeError("Deployment superseded while pulling the image")

        image = resolve(current.split("@")[0], sha)
        pending = stamp.with_suffix(".tmp")
        if image == current:
            check_tip()
            site.verify(image, filing)
        else:
            try:
                site.replace(image, filing, before_start=check_tip)
            except ReleaseRejected:
                pending.write_text(f"rejected {sha} {current}\n")
                pending.replace(stamp)
                raise
        pending.write_text(f"verified {sha} {image}\n")
        pending.replace(stamp)
        print(f"Verified {sha} at {image}")


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    state = Path(os.getenv("XDG_STATE_HOME") or Path.home() / ".local/state")
    poll(Site("rust-blog-private", 8443, state / "rust-blog-private"))
