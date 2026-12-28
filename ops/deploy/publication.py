"""Check the public Actions results without installing a GitHub token on the host."""

import json
import re
from urllib.request import Request, urlopen


API = "https://api.github.com/repos/floation-cutie/rust-blog"
WORKFLOW = "image-and-deploy.yml"
PUSH_STEP = "Push the tested digest to private SWR"


def github(path):
    request = Request(API + path, headers={"Accept": "application/vnd.github+json",
                                           "Cache-Control": "no-cache"})
    with urlopen(request, timeout=20) as response:
        return json.load(response)


def master():
    ref = github("/git/ref/heads/master")
    sha = ref["object"]["sha"]
    if (ref["ref"] != "refs/heads/master" or ref["object"]["type"] != "commit"
            or not re.fullmatch(r"[0-9a-f]{40}", sha)):
        raise ValueError("Unexpected master ref")
    return sha


def published(sha):
    runs = github(f"/actions/workflows/{WORKFLOW}/runs?branch=master&head_sha={sha}"
                  "&event=workflow_run&per_page=1&exclude_pull_requests=true")["workflow_runs"]
    if not runs:
        return False
    run = runs[0]
    if (run["path"] != f".github/workflows/{WORKFLOW}" or run["event"] != "workflow_run"
            or run["head_branch"] != "master" or run["head_sha"] != sha
            or run["status"] != "completed" or run["conclusion"] != "success"):
        return False

    # A green run can still have skipped the actual push when master advanced.
    jobs = github(f"/actions/runs/{run['id']}/attempts/{run['run_attempt']}/jobs")["jobs"]
    return any(
        job["name"] == "publish" and job["head_sha"] == sha and job["conclusion"] == "success"
        and any(step["name"] == PUSH_STEP and step["conclusion"] == "success"
                for step in job["steps"])
        for job in jobs
    )
