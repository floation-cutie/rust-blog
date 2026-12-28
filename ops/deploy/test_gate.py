import unittest

from ops.deploy.gate import eligible


class DeliveryGateTests(unittest.TestCase):
    def test_only_current_successful_master_push_can_deploy(self):
        repository = "example/rust-blog"
        tip = "a" * 40
        swr = "swr.cn-east-3.myhuaweicloud.com/example/blog"
        image = swr + "@sha256:" + "b" * 64
        run = {
            "path": ".github/workflows/ci.yml", "event": "push", "conclusion": "success",
            "head_repository": {"full_name": repository}, "head_branch": "master", "head_sha": tip,
        }
        self.assertTrue(eligible(run, repository, tip, image, swr))
        for change in [
            {"event": "pull_request"}, {"event": "workflow_dispatch"},
            {"conclusion": "failure"}, {"conclusion": "cancelled"}, {"conclusion": "skipped"},
            {"head_repository": {"full_name": "fork/rust-blog"}}, {"head_branch": "topic"},
            {"path": ".github/workflows/nightly.yml"}, {"head_sha": "c" * 40},
        ]:
            with self.subTest(change=change):
                self.assertFalse(eligible(run | change, repository, tip, image, swr))

        for invalid in ["", swr + ":latest", image[:-1], image.replace("/blog@", "/other@")]:
            with self.subTest(image=invalid):
                self.assertFalse(eligible(run, repository, tip, invalid, swr))
