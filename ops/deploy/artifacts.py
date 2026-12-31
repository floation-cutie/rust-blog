"""Receive one trusted Actions ZIP and pass its single tar to the Rust verifier."""

from contextlib import contextmanager
import hashlib
import json
from pathlib import Path
import re
import stat
import subprocess
import tempfile
from urllib.error import URLError
from urllib.request import Request, urlopen
from zipfile import ZipFile

from ops.deploy.publication import API, WORKFLOW
from ops.deploy.receipts import verified_pair


REPOSITORY = API.split("/repos/")[1]
MAX_TAR = 128 * 1024 * 1024
MAX_ZIP = MAX_TAR + 1024 * 1024


class Actions:
    def __init__(self, token_file):
        self.token_file = token_file

    @contextmanager
    def open(self, path):
        request = Request(f"{API}/{path}", headers={"Cache-Control": "no-cache"})
        # GitHub redirects the ZIP request to a short-lived storage URL.
        token = self.token_file.read_text().strip()
        request.add_unredirected_header("Authorization", f"Bearer {token}")
        try:
            with urlopen(request, timeout=30) as response:
                yield response
        except URLError:
            raise RuntimeError("GitHub Actions request failed") from None

    def get(self, path):
        with self.open(path) as response:
            return json.load(response)

    def master(self):
        ref = self.get("git/ref/heads/master")
        sha = ref["object"]["sha"]
        if (ref["ref"] != "refs/heads/master" or ref["object"]["type"] != "commit"
                or not re.fullmatch(r"[a-f0-9]{40}", sha)):
            raise ValueError("Invalid master ref")
        return sha

    def receipt(self, sha, repository):
        runs = self.get(f"actions/workflows/{WORKFLOW}/runs?branch=master&head_sha={sha}"
                        "&event=workflow_run&per_page=1")["workflow_runs"]
        if runs and runs[0]["head_sha"] == sha:
            return verified_pair(runs[0], REPOSITORY, repository, self.get)
        return None

    def stage(self, pair, tool, root):
        with self.open(f"actions/artifacts/{pair.artifact}/zip") as stream:
            stage_archive(stream, pair, tool, root)


def copy_checked(source, target, limit, expected):
    digest = hashlib.sha256()
    with target.open("xb") as out:
        while chunk := source.read(1024 * 1024):
            limit -= len(chunk)
            if limit < 0:
                raise ValueError("Oversized release")
            digest.update(chunk)
            out.write(chunk)
    if digest.hexdigest() != expected:
        raise ValueError("Release checksum mismatch")


def stage_archive(stream, pair, tool, root):
    # Downloads and credentials stay outside the container's bind mount.
    with tempfile.TemporaryDirectory(dir=root.parent) as tmp:
        archive = Path(tmp) / "archive.zip"
        tar = Path(tmp) / "content.tar"
        copy_checked(stream, archive, MAX_ZIP, pair.archive.removeprefix("sha256:"))
        with ZipFile(archive) as outer:
            members = outer.infolist()
            if len(members) != 1:
                raise ValueError("Expected exactly one content tar")
            member = members[0]
            if (member.orig_filename != f"{pair.revision}.tar" or member.file_size > MAX_TAR
                    or stat.S_IFMT(member.external_attr >> 16) not in (0, stat.S_IFREG)):
                raise ValueError("Invalid archive member")
            with outer.open(member) as data:
                copy_checked(data, tar, MAX_TAR, pair.content)
        # Only published content needs to be readable by the non-root container.
        subprocess.run([tool, "stage", tar, pair.content, pair.revision, root],
                       check=True, umask=0o022)
