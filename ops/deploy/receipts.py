"""Find a compatible, successfully published app/content pair on this repository."""

from dataclasses import dataclass
import hashlib
import json
import os
import re
import subprocess

from ops.deploy.changes import posts_only
from ops.deploy.content import current_bundle
from ops.deploy.publication import PUSH_STEP, WORKFLOW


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


@dataclass(frozen=True)
class Receipt:
    revision: str
    run: int
    attempt: int
    artifact: int
    archive: str
    image: str
    content: str
    pushed: bool


def verified_pair(run, repository, swr, get):
    """Share the same publication checks on the runner and the receiving host."""
    sha = run["head_sha"]
    if (not swr or not re.fullmatch(r"[0-9a-f]{40}", sha)
            or run["event"] != "workflow_run" or run["path"] != f".github/workflows/{WORKFLOW}"
            or run["head_repository"]["full_name"] != repository
            or run["conclusion"] != "success" or run["status"] != "completed"
            or run["head_branch"] != "master"):
        return None
    url = f"actions/runs/{run['id']}"
    attempt = run["run_attempt"]
    jobs = get(f"{url}/attempts/{attempt}/jobs")["jobs"]
    matches = [job for job in jobs if job["name"] == "publish-pair"
               and job["head_sha"] == sha and job["conclusion"] == "success"]
    if len(matches) != 1:
        return None
    steps = {step["name"]: step["conclusion"] for step in matches[0]["steps"]}
    built = steps.get("Build and test the image before accessing SWR")
    if (steps.get("Upload verified posts") != "success" or built not in ("success", "skipped")
            or steps.get(PUSH_STEP) != built):
        return None
    pattern = prefix(swr, attempt) + r"([a-f0-9]{64})-([a-f0-9]{64})"
    artifacts = get(f"{url}/artifacts")["artifacts"]
    live = [(item, match) for item in artifacts
            if not item["expired"] and (match := re.fullmatch(pattern, item["name"]))]
    if len(live) != 1:
        return None
    artifact, match = live[0]
    if not re.fullmatch(r"sha256:[a-f0-9]{64}", artifact.get("digest") or ""):
        return None
    return Receipt(sha, run["id"], attempt, artifact["id"], artifact["digest"],
                   f"{swr}@sha256:{match[1]}", match[2], built == "success")


def reusable_image(repository, revision, swr):
    """Bound the lookup. Expired or missing evidence requires a full build."""
    if not swr:
        return None
    runs = api(f"actions/workflows/{WORKFLOW}/runs?branch=master&event=workflow_run"
               "&status=success&per_page=10")["workflow_runs"]
    for run in runs:
        if not posts_only(run["head_sha"], revision, allow_empty=True):
            continue
        if pair := verified_pair(run, repository, swr, api):
            return pair.image.split("@")[1]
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
