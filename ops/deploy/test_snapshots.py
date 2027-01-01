from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, call

from ops.deploy.release import ReleaseRejected
from ops.deploy.snapshots import Snapshot, Snapshots


def version(char, filing="", image="first"):
    return Snapshot(char * 40, image, char * 64, filing)


class SnapshotTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.site = Mock(state=Path(tmp.name).resolve())
        self.site.running.return_value = True
        self.store = Snapshots(self.site)
        self.link = self.store.root / "current"
        self.dirs = self.store.root / "releases"

    def activate(self, item, check=lambda: None):
        (self.dirs / item.content).mkdir(parents=True, exist_ok=True)
        self.store.activate(item, check)

    def test_stale_candidate_never_visible(self):
        self.activate(version("a"))
        changed = Mock(side_effect=RuntimeError("tip changed"))
        with self.assertRaises(RuntimeError):
            self.activate(version("b"), changed)
        self.assertEqual(self.link.resolve(), self.dirs / version("a").content)
        self.assertFalse((self.dirs / version("b").content).exists())
        self.assertIsNone(Snapshots(self.site).pending)
        self.site.apply.assert_called_once()

    def test_restore_previous_image_filing_and_pointer_on_failed_probe(self):
        old, new = version("a", "old"), version("b", "new", "second")
        self.activate(old)
        self.site.apply.side_effect = [RuntimeError("probe failed"), None]
        with self.assertRaises(ReleaseRejected):
            self.activate(new)
        self.site.apply.assert_called_with(old, None)
        self.assertEqual(self.site.pause.call_args_list, [call(old), call(new)])
        self.assertEqual(self.link.resolve(), self.dirs / old.content)
        self.assertEqual(Snapshots(self.site).active, old)
        with self.assertRaisesRegex(RuntimeError, "retry"):
            self.activate(new)
        self.assertEqual(self.site.apply.call_count, 3)

    def test_failed_confirmation_reverts_a_live_update(self):
        old, new = version("a"), version("b")
        self.activate(old)
        save = self.store.save

        def fail_confirmation():
            if self.store.active == new:
                raise OSError("journal unavailable")
            save()

        self.store.save = fail_confirmation
        with self.assertRaises(ReleaseRejected):
            self.activate(new)
        self.site.pause.assert_not_called()
        self.site.apply.assert_called_with(old, None)
        self.assertEqual(Snapshots(self.site).active, old)
        self.assertEqual(self.link.resolve(), self.dirs / old.content)
        self.assertFalse((self.dirs / new.content).exists())

    def test_first_failure_goes_offline(self):
        self.site.apply.side_effect = RuntimeError("bad image")
        with self.assertRaises(ReleaseRejected):
            self.activate(version("a"))
        self.site.stop.assert_called_once()
        self.assertFalse(self.link.is_symlink())
        self.assertIsNone(Snapshots(self.site).active)

    def test_crash_and_failed_recovery_preserve_last_confirmation(self):
        self.activate(version("a"))
        self.site.apply.side_effect = [SystemExit(), RuntimeError("offline"), None]
        with self.assertRaises(SystemExit):
            self.activate(version("b"))
        self.assertEqual(self.link.resolve(), self.dirs / version("b").content)
        with self.assertRaises(RuntimeError):
            Snapshots(self.site).recover()
        self.assertEqual(Snapshots(self.site).pending, version("b"))
        Snapshots(self.site).recover()
        self.assertEqual(self.link.resolve(), self.dirs / version("a").content)
        self.assertEqual(Snapshots(self.site).rejected, version("b"))

    def test_only_two_confirmed_directories_remain(self):
        for letter in "abc":
            self.activate(version(letter))
        self.assertEqual(Snapshots(self.site).history, [version("c"), version("b")])
        self.assertEqual({p.name for p in self.dirs.iterdir()}, {version("c").content, version("b").content})
        self.assertTrue(version("b").same_process(version("a")))
        self.assertFalse(version("c", "new").same_process(version("b")))
