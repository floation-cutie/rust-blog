"""Run the host command against local Git repositories and a recording Makefile."""

import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from ops.deploy.receive import git, receive, require_current


REPOSITORY = "swr.cn-east-3.myhuaweicloud.com/example/blog"
IMAGE = REPOSITORY + "@sha256:" + "a" * 64


class ReceiverTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.addCleanup(os.chdir, Path.cwd())
        os.chdir(tmp.name)
        self.config = Path.cwd()
        (self.config / "repository").write_text(REPOSITORY)
        self.receipt = self.config / "receipt"
        isolated = patch.dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
        isolated.start()
        self.addCleanup(isolated.stop)

        git("init", "-q", "-b", "master", "remote")
        Path("remote/Makefile").write_text(
            "deploy:\n\t@echo \"$$BLOG_RELEASE_SHA $$BLOG_IMAGE $$BLOG_ICP_NUMBER\" > ../receipt\n"
        )
        git("-C", "remote", "add", "Makefile")
        self.old = self.advance()
        git("clone", "-q", "remote", "host")
        os.chdir("host")
        self.current = self.advance()

    def advance(self):
        git("-C", str(self.config / "remote"), "-c", "user.name=Test", "-c",
            "user.email=test@example.org", "commit", "--allow-empty", "-qm", "update")
        return git("-C", str(self.config / "remote"), "rev-parse", "HEAD")

    def test_only_the_current_commit_reaches_make(self):
        (self.config / "icp-number").write_text("测试ICP备00000000号-1\n")
        receive(self.current, IMAGE, self.config)
        require_current(self.current)
        self.assertEqual(self.receipt.read_text().strip(),
                         f"{self.current} {IMAGE} 测试ICP备00000000号-1")
        self.advance()
        with self.assertRaisesRegex(RuntimeError, "superseded"):
            require_current(self.current)

    def test_multiline_number_never_reaches_make(self):
        (self.config / "icp-number").write_text("first\nsecond\n")
        with self.assertRaisesRegex(ValueError, "single line"):
            receive(self.current, IMAGE, self.config)
        self.assertFalse(self.receipt.exists())

    def test_rejects_stale_wrong_repository_and_tags_before_apply(self):
        with self.assertRaisesRegex(RuntimeError, "superseded"):
            receive(self.old, IMAGE, self.config)
        for image in ["", REPOSITORY + ":latest", IMAGE[:-1], "other/" + IMAGE]:
            with self.assertRaises(ValueError):
                receive(self.current, image, self.config)
        self.assertEqual(git("rev-parse", "HEAD"), self.old)
        self.assertFalse(self.receipt.exists())
