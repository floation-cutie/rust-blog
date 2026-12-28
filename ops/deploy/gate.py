"""Validate the triggering CI run again after waiting for private delivery."""

import json
import os
from pathlib import Path
import re
import subprocess


def eligible(run, repository, tip, image, swr):
    return (
        run["path"] == ".github/workflows/ci.yml"
        and run["event"] == "push"
        and run["conclusion"] == "success"
        and run["head_repository"]["full_name"] == repository
        and run["head_branch"] == "master"
        and run["head_sha"] == tip
        and bool(swr)
        and re.fullmatch(re.escape(swr) + r"@sha256:[a-f0-9]{64}", image) is not None
    )


if __name__ == "__main__":
    run = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())["workflow_run"]
    repository = os.environ["GITHUB_REPOSITORY"]
    tip = subprocess.check_output(
        ["gh", "api", f"repos/{repository}/git/ref/heads/master", "--jq", ".object.sha"],
        text=True,
    ).strip()
    if run["head_sha"] != tip:
        print(f"::notice::Skipping superseded commit {run['head_sha']}")
    elif not eligible(run, repository, tip, os.environ["BLOG_IMAGE"], os.environ["SWR_REPOSITORY"]):
        raise SystemExit("CI event or published digest is not eligible for delivery")
    else:
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            print("ready=true", file=output)
