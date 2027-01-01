"""A single host lock covers download, activation and recovery."""

from dataclasses import asdict, dataclass
import json
import os
import re
import shutil

from ops.deploy.release import ReleaseRejected


@dataclass(frozen=True)
class Snapshot:
    revision: str
    image: str
    content: str
    filing: str

    def __post_init__(self):
        if (not re.fullmatch(r"[0-9a-f]{40}", self.revision)
                or not re.fullmatch(r"[0-9a-f]{64}", self.content)):
            raise ValueError("Invalid revision or content digest")

    def same_process(self, other):
        return other is not None and (self.image, self.filing) == (other.image, other.filing)


def sync_directory(path):
    fd = os.open(path, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


class Snapshots:
    """Reopen under the deployment lock on each tick. Never trust current as history."""

    def __init__(self, site):
        self.site = site
        self.root = site.state / "content"
        self.record = site.state / "snapshots.json"
        data = json.loads(self.record.read_text()) if self.record.exists() else {}
        self.history = [Snapshot(**item) for item in data.get("history", [])]
        self.pending = Snapshot(**data["pending"]) if data.get("pending") else None
        self.rejected = Snapshot(**data["rejected"]) if data.get("rejected") else None

    @property
    def active(self):
        return self.history[0] if self.history else None

    def save(self):
        tmp = self.record.with_suffix(".tmp")
        with tmp.open("w") as out:
            json.dump(dict(history=self.history, pending=self.pending, rejected=self.rejected),
                      out, default=asdict)
            out.flush()
            os.fsync(out.fileno())
        tmp.replace(self.record)
        sync_directory(self.site.state)

    def point(self, release):
        link = self.root / "next"
        link.unlink(missing_ok=True)
        link.symlink_to(f"releases/{release.content}")
        link.replace(self.root / "current")
        sync_directory(self.root)

    def recover(self):
        """Repair an interrupted update before making any remote requests."""
        active = self.active
        if active:
            link = self.root / "current"
            if (not self.pending and link.is_symlink()
                    and os.readlink(link) == f"releases/{active.content}"
                    and self.site.running(active)):
                return
            self.site.validate(active)
            if self.pending and not active.same_process(self.pending):
                self.site.pause(self.pending)
            self.point(active)
            self.site.apply(active, None)
        elif self.pending:
            self.site.stop(self.pending)
            (self.root / "current").unlink(missing_ok=True)
        if self.pending:
            self.rejected, self.pending = self.pending, None
            self.save()
            self.prune()

    def activate(self, candidate, check_inputs):
        if candidate == self.rejected:
            raise RuntimeError("Refusing to retry a rejected release")
        if candidate == self.active:
            return
        try:
            self.site.validate(candidate)
            self.site.prepare(candidate, self.active)
            check_inputs()
        except (Exception, KeyboardInterrupt):
            self.prune()
            raise
        confirmed = self.history
        self.pending = candidate
        self.save()
        try:
            # An older app must never consume data intended for a different pair.
            if self.active and not candidate.same_process(self.active):
                self.site.pause(self.active)
            self.point(candidate)
            self.site.apply(candidate, self.active)
            self.history = [candidate, *confirmed[:1]]
            self.pending = self.rejected = None
            self.save()
        except (Exception, KeyboardInterrupt) as error:
            # Confirmation can fail after the new content is already live.
            self.history, self.pending = confirmed, candidate
            self.recover()
            raise ReleaseRejected("Candidate rejected, prior state restored") from error
        self.prune()

    def prune(self):
        keep = {item.content for item in self.history}
        for path in (self.root / "releases").iterdir():
            if (re.fullmatch(r"[0-9a-f]{64}", path.name) and path.name not in keep
                    and not path.is_symlink() and path.is_dir()):
                shutil.rmtree(path)
