from pathlib import Path
import tempfile
import unittest
from unittest.mock import call, patch

from ops.deploy.poll import poll, resolve
from ops.deploy.release import ReleaseRejected, Site


SHA = "c" * 40
REPO = "swr.cn-east-3.myhuaweicloud.com/example/blog"
OLD = REPO + "@sha256:" + "a" * 64
NEW = REPO + "@sha256:" + "b" * 64
FILING = "测试ICP备00000000号-1"


class PollTests(unittest.TestCase):
    def mock(self, target, **kwargs):
        mock = patch(target, **kwargs)
        self.addCleanup(mock.stop)
        return mock.start()

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        state = Path(tmp.name)
        self.site = Site("test", 8443, state)
        self.record = state / "releases"
        self.record.write_text(f"{OLD}\t{FILING}\n")
        self.stamp = state / "poll-result"
        self.mock("ops.deploy.poll.Path.home", return_value=state)
        self.filing = state / ".config/rust-blog/icp-number"
        self.filing.parent.mkdir(parents=True)
        self.filing.write_text(FILING + "\n")
        self.tip = self.mock("ops.deploy.poll.master", return_value=SHA)
        self.published = self.mock("ops.deploy.poll.published", return_value=True)
        self.pull = self.mock("ops.deploy.poll.docker", return_value="Digest: " + NEW.split("@")[1])
        self.docker = self.mock("ops.deploy.release.docker")
        self.start = self.mock("ops.deploy.release.Site.start")

    def test_only_verified_swr_installations(self):
        self.record.write_text(OLD.replace("swr.", "fake."))
        with self.assertRaises(ValueError):
            poll(self.site)
        self.record.unlink()
        with self.assertRaises(FileNotFoundError):
            poll(self.site)
        self.tip.assert_not_called()

    def test_interleaved_or_unpublished_update_does_not_pull(self):
        with self.site.locked(), self.assertRaises(BlockingIOError):
            poll(self.site)
        self.published.return_value = False
        poll(self.site)
        self.pull.assert_not_called()
        self.docker.assert_not_called()
        self.assertFalse(self.stamp.exists())

    def test_missing_or_ambiguous_digest(self):
        for output in ("", "Digest: latest", (self.pull.return_value + "\n") * 2):
            self.pull.return_value = output
            with self.assertRaises(RuntimeError):
                resolve(REPO, SHA)

    def test_filing_changes_while_pulling(self):
        def remove_filing(*args, **kwargs):
            self.filing.unlink()
            return self.pull.return_value

        self.pull.side_effect = remove_filing
        with self.assertRaisesRegex(RuntimeError, "Filing changed"):
            poll(self.site)
        self.start.assert_not_called()
        self.assertFalse(self.stamp.exists())

    def test_master_advances_after_pull(self):
        self.tip.side_effect = [SHA, "d" * 40]
        with self.assertRaisesRegex(RuntimeError, "superseded"):
            poll(self.site)
        self.docker.assert_any_call("pull", "--platform", "linux/amd64", NEW)
        self.start.assert_not_called()
        self.assertFalse(self.stamp.exists())

    def test_changed_digest_and_second_tick(self):
        poll(self.site)
        self.pull.assert_called_once_with("pull", "--platform", "linux/amd64", f"{REPO}:{SHA}",
                                          timeout=180)
        self.start.assert_called_once_with(NEW, FILING)
        self.assertEqual(self.record.read_text(), f"{NEW}\t{FILING}\n{OLD}\t{FILING}\n")
        with patch.object(self.site, "verify_image") as verify:
            poll(self.site)
            verify.assert_called_once_with(NEW)
        self.published.assert_called_once_with(SHA)
        self.assertEqual(self.pull.call_count, 1)

    def test_same_digest_checks_https_without_replacing_containers(self):
        self.pull.return_value = "Digest: " + OLD.split("@")[1]
        with patch.object(self.site, "verify") as verify:
            poll(self.site)
            verify.assert_called_once_with(OLD, FILING)
        self.start.assert_not_called()
        self.assertEqual(self.stamp.read_text().strip(), f"verified {SHA} {OLD}")

    def test_filing_change_on_verified_commit_with_same_image(self):
        self.stamp.write_text(f"verified {SHA} {OLD}\n")
        self.pull.return_value = "Digest: " + OLD.split("@")[1]
        self.filing.unlink()
        poll(self.site)
        self.start.assert_called_once_with(OLD, "")
        self.assertEqual(self.record.read_text(), f"{OLD}\n{OLD}\t{FILING}\n")
        self.filing.write_text("  " + FILING + "\n")
        poll(self.site)
        self.assertEqual(self.start.call_args_list[-1], call(OLD, FILING))
        self.assertEqual(self.record.read_text(), f"{OLD}\t{FILING}\n{OLD}\n")

    def test_rejected_number_restores_previous_and_allows_correction(self):
        self.filing.write_text("bad")
        self.start.side_effect = [RuntimeError("footer mismatch"), None, None]
        with self.assertRaises(ReleaseRejected):
            poll(self.site)
        with self.assertRaisesRegex(RuntimeError, "Refusing to retry"):
            poll(self.site)
        self.assertEqual(self.start.call_args_list, [call(NEW, "bad"), call(OLD, FILING)])
        self.assertEqual(self.record.read_text(), f"{OLD}\t{FILING}\n")
        self.filing.write_text(FILING)
        poll(self.site)
        self.assertEqual(self.start.call_args_list[-1], call(NEW, FILING))

    def test_invalid_filing_stops_before_network_or_container_changes(self):
        self.filing.write_text("abc\ndef")
        with self.assertRaisesRegex(ValueError, "single line"):
            poll(self.site)
        self.tip.assert_not_called()
        self.start.assert_not_called()

    def test_rollback_suppresses_repeated_disruption_until_next_commit(self):
        self.start.side_effect = [RuntimeError("unhealthy"), None, None]
        with self.assertRaises(ReleaseRejected):
            poll(self.site)
        with self.assertRaisesRegex(RuntimeError, "Refusing to retry"):
            poll(self.site)
        self.assertEqual(self.start.call_args_list, [call(NEW, FILING), call(OLD, FILING)])
        self.assertEqual(self.record.read_text(), f"{OLD}\t{FILING}\n")
        self.tip.return_value = "d" * 40
        poll(self.site)
        self.assertEqual(self.start.call_count, 3)

    def test_legacy_rejection_still_suppresses_retries(self):
        self.stamp.write_text(f"rejected {SHA} {OLD}\n")
        with self.assertRaisesRegex(RuntimeError, "Refusing to retry"):
            poll(self.site)
        self.pull.assert_not_called()

    def test_transient_failure_does_not_block_retry(self):
        self.pull.side_effect = [TimeoutError(), self.pull.return_value]
        with self.assertRaises(TimeoutError):
            poll(self.site)
        self.assertFalse(self.stamp.exists())
        poll(self.site)
        self.start.assert_called_once_with(NEW, FILING)
