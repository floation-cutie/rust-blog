"""Choose CI work and independently gate publication for the triggering attempt."""

import json
import os
from pathlib import Path
import sys

from ops.deploy.changes import posts_only
from ops.deploy.receipts import api, reusable_image


FULL = {"check", "build-test", "e2e", "loadtest-smoke"}
POSTS = {"content-test"}


def ci_path(event, payload, revision, repository, swr, split):
    if event == "pull_request":
        # Actions checks out the proposed merge result, including the base.
        base = payload["pull_request"]["base"]["sha"]
    elif event == "push":
        base = payload["before"]
    else:
        return "full"
    if not posts_only(base, revision):
        return "full"
    if event == "push" and split and not reusable_image(repository, revision, swr):
        # Bootstrap, or recover a program update that never made it to SWR.
        return "full"
    return "posts"


def checked_path(jobs, revision):
    results = {}
    for job in jobs:
        name = job["name"]
        if job["head_sha"] != revision or name in results:
            raise ValueError("Wrong revision or duplicate CI job")
        results[name] = job["conclusion"]
    for path, required in (("full", FULL), ("posts", POSTS)):
        expected = {name: "success" if name in required else "skipped" for name in FULL | POSTS}
        if results == {"changes": "success", **expected}:
            return path
    raise ValueError("Missing or unsuccessful checks for this CI path")


def publication(run, revision, repository, swr, split):
    if (run["path"] != ".github/workflows/ci.yml" or run["event"] != "push"
            or run["head_repository"]["full_name"] != repository or run["head_branch"] != "master"
            or run["head_sha"] != revision or run["head_commit"]["id"] != revision
            or not run["head_commit"]["message"]
            or "[skip swr]" in run["head_commit"]["message"].lower()
            or run["conclusion"] != "success"):
        raise ValueError("Ineligible CI run")
    if api("git/ref/heads/master")["object"]["sha"] != revision:
        return "stale", ""
    jobs = api(f"actions/runs/{run['id']}/attempts/{run['run_attempt']}/jobs?per_page=100")
    if jobs["total_count"] != len(jobs["jobs"]):
        raise ValueError("Incomplete CI job list")
    path = checked_path(jobs["jobs"], revision)
    if path == "full":
        return ("pair" if split else "bundled"), ""
    if not split:
        return "preview", ""
    digest = reusable_image(repository, revision, swr)
    if not digest:
        raise ValueError("Application evidence expired after CI. Run full push validation again.")
    return "posts", digest


def main(command):
    env = os.environ
    payload = json.loads(Path(env["GITHUB_EVENT_PATH"]).read_text())
    split = env.get("POST_RELEASES_ENABLED") == "true"
    args = env["GITHUB_SHA"], env["GITHUB_REPOSITORY"], env.get("SWR_REPOSITORY", "")
    if command == "ci":
        path = ci_path(env["GITHUB_EVENT_NAME"], payload, *args, split)
        digest = ""
    elif command == "publish":
        path, digest = publication(payload["workflow_run"], *args, split)
    else:
        raise ValueError("Expected ci or publish")
    print(f"Selected {path} for {env['GITHUB_SHA']}")
    with open(env["GITHUB_OUTPUT"], "a") as out:
        print(f"path={path}\nreuse={digest}", file=out)


if __name__ == "__main__":
    main(sys.argv[1])
