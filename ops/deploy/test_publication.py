import unittest
from unittest.mock import patch

from ops.deploy.publication import master, published, PUSH_STEP


SHA = "a" * 40


class PublicationTests(unittest.TestCase):
    @patch("ops.deploy.publication.github")
    def test_master_must_be_a_full_commit(self, github):
        ref = {"type": "commit", "sha": SHA}
        github.return_value = {"ref": "refs/heads/master", "object": ref}
        self.assertEqual(master(), SHA)
        for ref["sha"] in ("latest", SHA + "\n", SHA[:12], "z" * 40):
            with self.assertRaises(ValueError):
                master()

    @patch("ops.deploy.publication.github")
    def test_only_the_matching_run_can_authorize_a_pull(self, github):
        run = dict(id=14, run_attempt=2, head_sha=SHA, event="workflow_run", head_branch="master",
                   status="completed", conclusion="success", path=".github/workflows/image-and-deploy.yml")
        github.return_value = {"workflow_runs": []}
        self.assertFalse(published(SHA))
        for key, value in [("event", "push"), ("path", "elsewhere"), ("status", "in_progress"),
                           ("head_branch", "test"), ("head_sha", "b" * 40), ("conclusion", "failure")]:
            github.return_value = {"workflow_runs": [{**run, key: value}]}
            self.assertFalse(published(SHA))

        step = dict(name=PUSH_STEP, conclusion="success")
        job = dict(name="publish", head_sha=SHA, conclusion="success", steps=[step])
        for candidate in (job, dict(job, head_sha="b" * 40), dict(job, name="deploy"),
                          dict(job, conclusion="failure"), dict(job, steps=[]),
                          dict(job, steps=[dict(step, conclusion="skipped")])):
            github.side_effect = [{"workflow_runs": [run]}, {"jobs": [candidate]}]
            self.assertEqual(published(SHA), candidate == job)
            github.assert_called_with("/actions/runs/14/attempts/2/jobs")
