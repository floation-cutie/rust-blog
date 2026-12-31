import unittest
from unittest.mock import patch

from ops.deploy.pipeline import FULL, POSTS, checked_path, ci_path, publication


SHA = "a" * 40
BASE = "b" * 40
REPO = "test/blog"
SWR = "swr.cn-east-3.myhuaweicloud.com/test/blog"
IMAGE = "sha256:" + "e" * 64


def jobs(required):
    return [dict(name=name, head_sha=SHA,
                 conclusion="success" if name in required or name == "changes" else "skipped")
            for name in FULL | POSTS | {"changes"}]


class PipelineTests(unittest.TestCase):
    @patch("ops.deploy.pipeline.reusable_image")
    @patch("ops.deploy.pipeline.posts_only")
    def test_select_ci(self, diff, image):
        diff.return_value = True
        pr = {"pull_request": {"base": {"sha": BASE}}}
        self.assertEqual(ci_path("pull_request", pr, SHA, REPO, SWR, True), "posts")
        diff.assert_called_once_with(BASE, SHA)
        push = {"before": BASE}
        self.assertEqual(ci_path("push", push, SHA, REPO, SWR, False), "posts")
        image.assert_not_called()
        image.return_value = None
        self.assertEqual(ci_path("push", push, SHA, REPO, SWR, True), "full")
        image.return_value = IMAGE
        self.assertEqual(ci_path("push", push, SHA, REPO, SWR, True), "posts")
        diff.return_value = False
        self.assertEqual(ci_path("push", push, SHA, REPO, SWR, True), "full")
        self.assertEqual(ci_path("workflow_dispatch", {}, SHA, REPO, SWR, True), "full")

    def test_attempt_must_have_all_required_checks_for_exactly_one_path(self):
        for expected, required in (("full", FULL), ("posts", POSTS)):
            valid = jobs(required)
            self.assertEqual(checked_path(valid, SHA), expected)
            for invalid in (valid[1:], valid + valid, jobs(set()), jobs(FULL | POSTS)):
                with self.assertRaises(ValueError):
                    checked_path(invalid, SHA)
            for job in valid:
                for field, value in (("head_sha", BASE), ("conclusion", "failure"),
                                     ("conclusion", "skipped" if job["conclusion"] == "success"
                                      else "success")):
                    with patch.dict(job, {field: value}), self.assertRaises(ValueError):
                        checked_path(valid, SHA)

    def setUp(self):
        self.run = dict(id=17, run_attempt=3, event="push", head_sha=SHA, head_branch="master",
                        head_repository={"full_name": REPO}, path=".github/workflows/ci.yml",
                        conclusion="success", head_commit={"id": SHA, "message": "update"})

    def publish(self, required, split):
        results = jobs(required)
        replies = [{"object": {"sha": SHA}}, {"total_count": len(results), "jobs": results}]
        with patch("ops.deploy.pipeline.api", side_effect=replies) as api:
            decision = publication(self.run, SHA, REPO, SWR, split)
            api.assert_called_with("actions/runs/17/attempts/3/jobs?per_page=100")
            return decision

    @patch("ops.deploy.pipeline.reusable_image")
    def test_release_modes_and_lost_evidence(self, image):
        self.assertEqual(self.publish(FULL, False), ("bundled", ""))
        self.assertEqual(self.publish(POSTS, False), ("preview", ""))
        self.assertEqual(self.publish(FULL, True), ("pair", ""))
        image.assert_not_called()
        image.return_value = IMAGE
        self.assertEqual(self.publish(POSTS, True), ("posts", IMAGE))
        image.return_value = None
        with self.assertRaises(ValueError):
            self.publish(POSTS, True)

    @patch("ops.deploy.pipeline.api")
    def test_ineligible_runs_never_reach_publication(self, api):
        for key, value in (("event", "pull_request"), ("event", "workflow_dispatch"),
                           ("head_branch", "other"), ("head_sha", BASE),
                           ("head_repository", {"full_name": "other/blog"}),
                           ("conclusion", "failure"), ("path", "other.yml"),
                           ("head_commit", {"id": SHA, "message": "[skip SWR]"})):
            with patch.dict(self.run, {key: value}), self.assertRaises(ValueError):
                publication(self.run, SHA, REPO, SWR, True)
        api.assert_not_called()
        api.return_value = {"object": {"sha": BASE}}
        self.assertEqual(publication(self.run, SHA, REPO, SWR, True), ("stale", ""))
