"""Exercise native Git hooks against disposable repositories only."""
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

GUARD = Path(__file__).resolve().with_name("drafts.py")


class DraftGuard(unittest.TestCase):
    def git(self, *args, blocked=False):
        result = subprocess.run(["git", *args], cwd=self.root, capture_output=True)
        if blocked:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b"Blocked a private draft", result.stderr)
        else:
            self.assertEqual(result.returncode, 0, result.stderr)

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.git("init", "-q")
        self.git("config", "user.name", "Author")
        self.git("config", "user.email", "author@example.org")
        self.git("config", "commit.gpgsign", "false")
        self.git("init", "--bare", "-q", "remote")
        subprocess.run([sys.executable, GUARD, "install"], cwd=self.root, check=True)
        self.drafts = self.root / "content/drafts"
        self.drafts.mkdir(parents=True)
        (self.drafts / ".gitkeep").write_text("\n")
        (self.root / ".gitignore").write_bytes((GUARD.parents[2] / ".gitignore").read_bytes())
        self.git("add", "-f", "content", ".gitignore")
        self.git("commit", "-qm", "Initial")

    def test_ignored_or_forced(self):
        (self.drafts / "private.md").write_text("Synthetic")
        self.git("check-ignore", "-q", "content/drafts/private.md")
        self.git("add", "content")
        self.git("diff", "--cached", "--exit-code")
        self.git("add", "-f", "content")
        self.git("commit", "-qm", "Forced", blocked=True)

    def test_push_blocks_a_draft_even_after_removing_it_from_the_index(self):
        (self.drafts / "private.md").write_text("Synthetic")
        self.git("add", "-f", "content/drafts/private.md")
        self.git("commit", "--no-verify", "-qm", "Bypass commit hook")
        self.git("rm", "--cached", "content/drafts/private.md")
        self.git("commit", "-qm", "Remove draft from tip")
        self.git("push", "./remote", "HEAD:refs/heads/topic", blocked=True)

    def test_push_checks_earlier_commits_even_on_new_branches(self):
        self.git("push", "./remote", "HEAD:refs/heads/clean")
        (self.drafts / ".gitkeep").write_text("Synthetic")
        self.git("commit", "--no-verify", "-qam", "Bypass commit hook")
        (self.drafts / ".gitkeep").write_text("\n")
        self.git("commit", "-qam", "Clean tip")
        self.git("push", "./remote", "HEAD:refs/heads/topic", blocked=True)
