from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from ops.deploy.receipts import artifact_name, reusable_image, upload


REPO = "example/blog"
SWR = "swr.cn-east-3.myhuaweicloud.com/example/blog"
IMAGE = "sha256:" + "f" * 64
REVISION = "a" * 40


class ReceiptTests(unittest.TestCase):
    def setUp(self):
        self.run = dict(id=47, run_attempt=2, head_sha="b" * 40, head_branch="master",
                        path=".github/workflows/image-and-deploy.yml", event="workflow_run",
                        head_repository={"full_name": REPO}, status="completed", conclusion="success")
        self.job = dict(name="publish-pair", head_sha="b" * 40, conclusion="success",
                        steps=[dict(name="Upload verified posts", conclusion="success")])
        self.artifact = dict(name=artifact_name(SWR, 2, IMAGE, "c" * 64), expired=False)

    def lookup(self, same=True, swr=SWR):
        responses = [{"workflow_runs": [self.run]}, {"jobs": [self.job]},
                     {"artifacts": [self.artifact]}]
        with patch("ops.deploy.receipts.api", side_effect=responses), patch(
            "ops.deploy.receipts.posts_only", return_value=same,
        ):
            return reusable_image(REPO, REVISION, swr)

    def test_reuse_only_matching_successful_pairs(self):
        self.assertEqual(self.lookup(), IMAGE)
        self.assertIsNone(self.lookup(same=False))
        self.assertIsNone(self.lookup(swr=SWR + "-other"))
        for record, field, value in [
            (self.run, "head_branch", "topic"), (self.run, "event", "pull_request"),
            (self.run, "run_attempt", 3), (self.run, "conclusion", "failure"),
            (self.run, "head_repository", {"full_name": "other/blog"}),
            (self.job, "name", "publish"), (self.job, "head_sha", REVISION),
            (self.job["steps"][0], "conclusion", "skipped"),
            (self.artifact, "expired", True), (self.artifact, "name", "unknown"),
        ]:
            with self.subTest(field=field), patch.dict(record, {field: value}):
                self.assertIsNone(self.lookup())

    @patch("ops.deploy.receipts.current_bundle")
    def test_upload_binds_exact_tar_and_distinguishes_preview(self, bundle):
        bundle.return_value = REVISION, Path("content.tar"), "c" * 64
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / "output"
            env = dict(GITHUB_SHA=REVISION, TESTED_SHA256="c" * 64, GITHUB_RUN_ATTEMPT="2",
                       SWR_REPOSITORY=SWR, IMAGE_DIGEST=IMAGE, GITHUB_OUTPUT=output)
            for path in ("pair", "posts"):
                upload(dict(env, RELEASE_PATH=path))
                self.assertEqual(output.read_text(), f"name={self.artifact['name']}\narchive=content.tar\n")
                output.unlink()
            upload(dict(env, RELEASE_PATH="preview", IMAGE_DIGEST=""))
            self.assertTrue(output.read_text().startswith("name=preview-v1-2-"))
            for change in (dict(IMAGE_DIGEST=""), dict(GITHUB_SHA="b" * 40),
                           dict(TESTED_SHA256="d" * 64)):
                with self.assertRaises(ValueError):
                    upload(dict(env, RELEASE_PATH="posts", **change))
