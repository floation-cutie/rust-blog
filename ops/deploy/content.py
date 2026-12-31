"""Build and verify a full release from a clean checkout without building an image."""

import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile


COMPILED = Path("bazel-bin/content/published_posts")
TOOL = Path("bazel-bin/crates/content-bundle/bin")


def source_commit(root):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root)

    commit = git("rev-parse", "--verify", "HEAD").decode().strip()
    posts = root / "content/posts"
    if posts.parent.is_symlink() or posts.is_symlink():
        raise ValueError("Post directories must be real directories")

    # Bazel's glob also sees ignored and untracked files. Compare its inputs
    # with Git blobs directly, including files hidden by skip-worktree.
    tracked = {}
    for entry in git("ls-tree", "-rz", commit, "--", "content/posts").split(b"\0"):
        if not entry:
            continue
        meta, name = entry.split(b"\t", 1)
        path = Path(os.fsdecode(name))
        if path.parent != Path("content/posts") or not path.name.endswith(".md"):
            continue
        mode, kind, blob = meta.split()
        if mode not in (b"100644", b"100755") or kind != b"blob":
            raise ValueError("Only regular Markdown files can be published")
        tracked[path] = blob
    actual = {p.relative_to(root) for p in posts.glob("*.md")}
    if actual != tracked.keys() or any(
        (root / path).is_symlink() or not (root / path).is_file() for path in actual
    ):
        raise ValueError("Expected only tracked, regular Markdown posts from HEAD")
    if tracked:
        hashes = git("hash-object", "--no-filters", "--", *tracked).splitlines()
        if hashes != list(tracked.values()):
            raise ValueError("Commit your post edits before packaging")
    if subprocess.run(["git", "diff", "--quiet", commit, "--"], cwd=root).returncode:
        raise ValueError("Build release bundles from a clean checkout")
    return commit


def pack(tool, compiled, commit, archive):
    digest = subprocess.check_output(
        [tool, "pack", compiled, commit, archive], text=True,
    ).strip()
    subprocess.run([tool, "verify", archive, digest, commit], check=True)
    return digest


def current_bundle():
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    archive = Path(".cache/content") / f"{commit}.tar"
    sha = hashlib.sha256()
    with archive.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(chunk)
    return commit, archive, sha.hexdigest()


def main(bazel):
    root = Path.cwd()
    commit = source_commit(root)
    subprocess.run([*bazel, "build", "//content:published", "//crates/content-bundle:bin"], check=True)
    output = Path(".cache/content")
    output.mkdir(parents=True, exist_ok=True)
    archive = output / f"{commit}.tar"
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        pending = Path(tmp) / "content.tar"
        digest = pack(TOOL, COMPILED, commit, pending)
        if source_commit(root) != commit:
            raise ValueError("HEAD changed during packaging")
        pending.replace(archive)
    print(f"source_commit={commit}\narchive={archive}\nsha256={digest}")


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (ValueError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
