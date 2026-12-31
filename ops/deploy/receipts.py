"""Find a compatible, successfully published app/content pair on this repository."""

import hashlib
import json
import os
import re
import subprocess

from ops.deploy.changes import posts_only
from ops.deploy.content import current_bundle
from ops.deploy.publication import WORKFLOW


def api(path):
    return json.loads(subprocess.check_output(
        ["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"],
    ))


def prefix(swr, attempt):
    # Bind the digest to its registry namespace without disclosing it in the name.
    key = hashlib.sha256(swr.encode()).hexdigest()
    return f"posts-v1-{attempt}-{key}-"


def artifact_name(swr, attempt, image, digest):
    if not re.fullmatch(r"[a-f0-9]{64}", digest):
        raise ValueError("Expected the tar SHA-256")
    if not swr or not re.fullmatch(r"sha256:[a-f0-9]{64}", image):
        raise ValueError("Missing application digest or repository")
    return prefix(swr, attempt) + image.split(":")[1] + "-" + digest


def reusable_image(repository, revision, swr):
    """Bound the lookup. Expired or missing evidence requires a full build."""
    if not swr:
        return None
    runs = api(f"actions/workflows/{WORKFLOW}/runs?branch=master&event=workflow_run"
               "&status=success&per_page=10")["workflow_runs"]
    for run in runs:
        if (run["event"] != "workflow_run" or run["path"] != f".github/workflows/{WORKFLOW}"
                or run["head_repository"]["full_name"] != repository
                or run["conclusion"] != "success" or run["status"] != "completed"
                or run["head_branch"] != "master"
                or not posts_only(run["head_sha"], revision, allow_empty=True)):
            continue
        url = f"actions/runs/{run['id']}"
        attempt = run["run_attempt"]
        jobs = api(f"{url}/attempts/{attempt}/jobs")["jobs"]
        if not any(
            job["name"] == "publish-pair" and job["head_sha"] == run["head_sha"]
            and job["conclusion"] == "success"
            and any(step["name"] == "Upload verified posts" and step["conclusion"] == "success"
                    for step in job["steps"])
            for job in jobs
        ):
            continue
        pattern = prefix(swr, attempt) + r"([a-f0-9]{64})-[a-f0-9]{64}"
        artifacts = api(f"{url}/artifacts")["artifacts"]
        matches = [match[1] for item in artifacts
                   if not item["expired"] and (match := re.fullmatch(pattern, item["name"]))]
        if len(matches) == 1:
            return "sha256:" + matches[0]
    return None


def upload(env):
    revision, archive, digest = current_bundle()
    if revision != env["GITHUB_SHA"] or digest != env["TESTED_SHA256"]:
        raise ValueError("Content changed after verification")
    attempt = env["GITHUB_RUN_ATTEMPT"]
    if env["RELEASE_PATH"] == "preview":
        name = f"preview-v1-{attempt}-{digest}"
    elif env["RELEASE_PATH"] in ("posts", "pair"):
        name = artifact_name(env["SWR_REPOSITORY"], attempt, env["IMAGE_DIGEST"], digest)
    else:
        raise ValueError("Expected a content release")
    with open(env["GITHUB_OUTPUT"], "a") as out:
        print(f"name={name}\narchive={archive}", file=out)


if __name__ == "__main__":
    upload(os.environ)
