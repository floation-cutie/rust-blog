"""Opt-in receiver for a separate, loopback-only paired deployment."""

import os
from pathlib import Path
import re
import signal

from ops.deploy.artifacts import Actions
from ops.deploy.paired_site import PairedSite
from ops.deploy.receive import read_filing
from ops.deploy.snapshots import Snapshot, Snapshots


def settings(config):
    repo = (config / "repository").read_text().strip()
    if not re.fullmatch(r"swr\.[a-z0-9-]+\.myhuaweicloud\.com/[a-z0-9_-]+/[a-z0-9._-]+", repo):
        raise ValueError("Expected a private SWR repository")
    return repo, read_filing(config)


def poll(site, actions, config):
    with site.locked():
        store = Snapshots(site)
        # Recover interrupted updates locally, including during an API outage.
        store.recover()
        repository, filing = settings(config)
        revision = actions.master()
        old = store.active
        if (old and old.revision == revision and old.filing == filing
                and old.image.startswith(repository + "@")):
            print(f"Already verified {revision}")
            return
        pair = actions.receipt(revision, repository)
        if not pair:
            print(f"Waiting for verified paired publication of {revision}")
            return
        if not old and not pair.pushed:
            raise RuntimeError("Bootstrap requires a full application and content publication")
        candidate = Snapshot(revision, pair.image, pair.content, filing)
        if store.rejected == candidate:
            raise RuntimeError("Refusing to retry a rejected release")
        actions.stage(pair, site.tool, site.root)

        def check_inputs():
            if (actions.receipt(revision, repository) != pair
                    or settings(config) != (repository, filing)
                    or actions.master() != revision):
                raise RuntimeError("Release superseded before activation")

        store.activate(candidate, check_inputs)
        print(f"Verified {revision} run {pair.run}/{pair.attempt} artifact {pair.artifact} "
              f"content {pair.content} image {pair.image}")


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    state = Path(os.getenv("XDG_STATE_HOME") or Path.home() / ".local/state")
    target = PairedSite("rust-blog-posts", 8444, state / "rust-blog-posts",
                        Path(os.environ["BLOG_BUNDLE_TOOL"]))
    github = Actions(Path(os.environ["CREDENTIALS_DIRECTORY"]) / "github-token")
    poll(target, github, Path.home() / ".config/rust-blog")
