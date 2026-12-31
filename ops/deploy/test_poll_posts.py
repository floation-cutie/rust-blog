from contextlib import nullcontext
from dataclasses import replace
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

from ops.deploy.paired_site import PairedSite
from ops.deploy.poll_posts import poll
from ops.deploy.receipts import Receipt
from ops.deploy.snapshots import Snapshot, Snapshots


REPO = "swr.cn-east-3.myhuaweicloud.com/test/blog"
PAIR = Receipt("a" * 40, 1, 1, 2, "sha256:" + "b" * 64, REPO + "@sha256:" + "c" * 64, "d" * 64, True)


class PollPostsTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.config = Path(tmp.name)
        (self.config / "repository").write_text(REPO)
        self.site = Mock(state=self.config, root=self.config / "content")
        self.site.locked = nullcontext
        self.actions = Mock()
        self.actions.master.return_value = PAIR.revision
        self.actions.receipt.return_value = PAIR
        self.actions.stage.side_effect = lambda p, tool, root: (
            root / "releases" / p.content
        ).mkdir(parents=True, exist_ok=True)

    def tick(self):
        poll(self.site, self.actions, self.config)

    def test_bootstrap_and_skip_duplicate(self):
        self.actions.receipt.return_value = replace(PAIR, pushed=False)
        with self.assertRaisesRegex(RuntimeError, "Bootstrap"):
            self.tick()
        self.actions.receipt.return_value = None
        self.tick()
        self.actions.stage.assert_not_called()
        self.actions.receipt.return_value = PAIR
        self.tick()
        self.tick()
        self.actions.stage.assert_called_once()
        self.site.apply.assert_called_once()

    @patch("ops.deploy.paired_site.time")
    def test_stale_in_memory_digest_times_out_without_pulling_or_restarting(self, clock):
        site = PairedSite("test", 8444, self.config, Path("tool"))
        site.compose = Mock()
        site.pull = Mock()
        site.process = Mock()
        site.verify_image = Mock()
        site.loaded = Mock(return_value=False)
        old = Snapshot(PAIR.revision, PAIR.image, PAIR.content, "")
        new = replace(old, revision="b" * 40, content="e" * 64)
        clock.monotonic.side_effect = [0, 1, 16]
        site.prepare(new, old)
        with self.assertRaisesRegex(RuntimeError, "Timed out"):
            site.apply(new, old)
        site.pull.assert_not_called()
        site.compose.assert_not_called()
        self.assertEqual(site.loaded.call_count, 2)

    def test_different_receipt_or_tip_stops_before_switch(self):
        self.actions.receipt.side_effect = [PAIR, replace(PAIR, artifact=3)]
        with self.assertRaisesRegex(RuntimeError, "superseded"):
            self.tick()
        self.actions.receipt.side_effect = None
        self.actions.master.side_effect = [PAIR.revision, "b" * 40]
        with self.assertRaisesRegex(RuntimeError, "superseded"):
            self.tick()
        self.assertFalse((self.site.root / "current").is_symlink())
        self.site.apply.assert_not_called()

    def test_recover_before_api_and_suppress_rejected_candidate(self):
        self.tick()
        new = replace(PAIR, revision="b" * 40, content="e" * 64, pushed=False)
        self.actions.master.return_value = new.revision
        self.actions.receipt.return_value = new
        self.site.apply.side_effect = [SystemExit(), None]
        with self.assertRaises(SystemExit):
            self.tick()
        self.actions.master.side_effect = OSError("network unavailable")
        with self.assertRaises(OSError):
            self.tick()
        store = Snapshots(self.site)
        self.assertEqual(store.active.content, PAIR.content)
        self.assertEqual(store.rejected.content, new.content)
        self.actions.master.side_effect = None
        with self.assertRaisesRegex(RuntimeError, "retry"):
            self.tick()
        self.assertEqual(self.actions.stage.call_count, 2)
