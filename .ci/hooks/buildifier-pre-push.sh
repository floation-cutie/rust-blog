#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/hook_runtime.sh"

files=()
while IFS= read -r file; do files+=("$file"); done < <(starlark_files)
if ((${#files[@]} == 0)); then
  exit 0
fi

if command -v buildifier >/dev/null 2>&1; then
  buildifier --lint=warn --mode=check "${files[@]}"
else
  "${BAZEL}" --batch --output_user_root="${BAZEL_OUTPUT_USER_ROOT}" run @buildifier_prebuilt//:buildifier -- --lint=warn --mode=check "${files[@]}"
fi
