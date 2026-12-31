from pathlib import Path
import subprocess
import tempfile
import unittest

from ops.deploy.changes import posts_only


class ChangeTests(unittest.TestCase):
    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, text=True).strip()

    def commit(self):
        self.git("add", "-A")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.org",
                 "commit", "-qm", "Fixture")
        return self.git("rev-parse", "HEAD")

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q")
        self.posts = self.root / "content/posts"
        self.posts.mkdir(parents=True)
        self.post = self.posts / "a.md"
        self.post.write_text("first")
        self.base = self.commit()

    def test_complete_range_including_add_edit_rename_and_removal(self):
        other = self.posts / "a second.md"
        other.write_text("other")
        self.post.write_text("changed")
        second = self.commit()
        self.assertTrue(posts_only(self.base, second, root=self.root))
        other.rename(self.posts / "renamed.md")
        self.post.unlink()
        last = self.commit()
        self.assertTrue(posts_only(second, last, root=self.root))
        self.assertTrue(posts_only(self.base, last, root=self.root))

    def test_rename_across_boundary_in_either_direction(self):
        outside = self.root / "elsewhere.md"
        self.post.rename(outside)
        second = self.commit()
        self.assertFalse(posts_only(self.base, second, root=self.root))
        outside.rename(self.post)
        self.assertFalse(posts_only(second, self.commit(), root=self.root))

    def test_mixed_push_includes_earlier_commits(self):
        (self.root / "app.rs").write_text("changed")
        second = self.commit()
        self.post.write_text("changed")
        tip = self.commit()
        self.assertTrue(posts_only(second, tip, root=self.root))
        for base in (self.base, tip, None, "", "0" * 40, "e" * 40, "HEAD~1"):
            self.assertFalse(posts_only(base, tip, root=self.root), base)
        self.assertFalse(posts_only(tip, second, root=self.root))

    def test_paths_and_modes(self):
        for name in ("nested/page.md", "README", "file.MD", "asset.png", "x.md\napp.rs"):
            path = self.posts / name
            path.parent.mkdir(exist_ok=True)
            path.write_text("other")
            self.assertFalse(posts_only(self.base, self.commit(), root=self.root), name)
            path.unlink()
        self.post.unlink()
        self.post.symlink_to("link.md")
        self.assertFalse(posts_only(self.base, self.commit(), root=self.root))
