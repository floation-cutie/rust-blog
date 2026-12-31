from pathlib import Path
import subprocess
import tempfile
import unittest

from ops.deploy.content import source_commit


class ContentInputTests(unittest.TestCase):
    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root)

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q")
        self.posts = self.root / "content/posts"
        self.posts.mkdir(parents=True)
        self.post = self.posts / "hello.md"
        self.post.write_text("published")
        (self.root / ".gitignore").write_text("ignored.md\ncontent/drafts/\n")
        self.git("add", ".")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.org",
                 "commit", "-qm", "Initial posts")

    def test_ignored_drafts_stay_local_but_extra_posts_fail(self):
        drafts = self.root / "content/drafts"
        drafts.mkdir()
        (drafts / "ignored.md").write_text("private")
        self.assertEqual(source_commit(self.root), self.git("rev-parse", "HEAD").decode().strip())
        for name in ["untracked.md", "ignored.md"]:
            extra = self.posts / name
            extra.write_text("unpublished")
            with self.assertRaises(ValueError):
                source_commit(self.root)
            extra.unlink()

    def test_changed_missing_and_linked_inputs_fail(self):
        self.post.write_text("uncommitted")
        with self.assertRaises(ValueError):
            source_commit(self.root)
        self.git("add", ".")
        with self.assertRaises(ValueError):
            source_commit(self.root)
        self.post.unlink()
        with self.assertRaises(ValueError):
            source_commit(self.root)
        other = self.root / "elsewhere"
        other.write_text("published")
        self.post.symlink_to(other)
        with self.assertRaises(ValueError):
            source_commit(self.root)
