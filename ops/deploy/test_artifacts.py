from dataclasses import replace
import hashlib
from io import BytesIO
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile, ZipInfo

from ops.deploy.artifacts import Actions, stage_archive
from ops.deploy.receipts import Receipt


SHA = "1" * 40


def package(name=SHA + ".tar", extra=False, link=False):
    stream = BytesIO()
    with ZipFile(stream, "w") as outer:
        entry = ZipInfo(name)
        if link:
            entry.external_attr = 0o120777 << 16
        outer.writestr(entry, b"posts")
        if extra:
            outer.writestr("extra", b"more")
    digest = "sha256:" + hashlib.sha256(stream.getvalue()).hexdigest()
    stream.seek(0)
    return stream, Receipt(SHA, 1, 1, 3, digest, "app", hashlib.sha256(b"posts").hexdigest(), True)


class ArtifactTests(unittest.TestCase):
    @patch("ops.deploy.artifacts.subprocess.run")
    def test_only_verified_zip_and_tar_reach_the_tool(self, run):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "content"
            for kwargs in (dict(name="../other"), dict(extra=True), dict(link=True)):
                with self.assertRaises(ValueError):
                    stage_archive(*package(**kwargs), "tool", root)
            for key in ("archive", "content"):
                data, pair = package()
                with self.assertRaises(ValueError):
                    stage_archive(data, replace(pair, **{key: "0" * 64}), "tool", root)
            with patch("ops.deploy.artifacts.MAX_ZIP", 8), self.assertRaises(ValueError):
                stage_archive(*package(), "tool", root)
            run.assert_not_called()
            data, pair = package()
            stage_archive(data, pair, "tool", root)
            self.assertEqual(run.call_args.args[0][3:], [pair.content, SHA, root])
            self.assertEqual(run.call_args.kwargs["umask"], 0o022)
            self.assertEqual(list(Path(tmp).iterdir()), [])

    @patch("ops.deploy.artifacts.urlopen")
    def test_auth_stays_on_the_original_request(self, open_url):
        with tempfile.TemporaryDirectory() as tmp:
            token = Path(tmp) / "credential"
            token.write_text("test-value")
            with Actions(token).open("actions/artifacts/1/zip"):
                request = open_url.call_args.args[0]
                self.assertNotIn("Authorization", request.headers)
                self.assertIn("Authorization", request.unredirected_hdrs)

    def test_other_commits_cannot_publish(self):
        client = Actions(None)
        with patch.object(client, "get", return_value={"workflow_runs": [{"head_sha": "2" * 40}]}):
            self.assertIsNone(client.receipt(SHA, "registry/blog"))
