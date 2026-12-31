"""Only complete, unambiguous diffs of published Markdown may skip the image."""

import re
import subprocess


def posts_only(base, head, *, root=None, allow_empty=False):
    if any(not re.fullmatch(r"[0-9a-f]{40}", sha or "") for sha in (base, head)):
        return False
    git = ["git", "--no-replace-objects"]
    if subprocess.run(
        [*git, "merge-base", "--is-ancestor", base, head], cwd=root,
        stderr=subprocess.DEVNULL,
    ).returncode:
        return False
    # A rename is a deletion plus an addition. Inspect both modes and both
    # names, with NUL delimiters so tabs and newlines cannot hide other paths.
    raw = subprocess.check_output(
        [*git, "diff", "--raw", "-z", "--no-renames", "--no-ext-diff",
         "--ignore-submodules=none", base, head, "--"], cwd=root,
    )
    if not raw:
        # A revert can match an older published tree exactly.
        return allow_empty
    records = raw.split(b"\0")
    if records.pop() or not records or len(records) % 2:
        return False
    modes = {b"000000", b"100644", b"100755"}
    for info, name in zip(records[::2], records[1::2]):
        before, after, _, _, status = info[1:].split()
        if (status not in (b"A", b"D", b"M") or before not in modes or after not in modes
                or not re.fullmatch(rb"content/posts/[^/]+\.md", name)):
            return False
    return True
