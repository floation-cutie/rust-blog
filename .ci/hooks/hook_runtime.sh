#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${repo_root}"

BAZEL_CMD=("${BAZEL:-bazel}")
if [[ -n "${BAZEL_OUTPUT_USER_ROOT:-}" ]]; then
  BAZEL_CMD+=("--output_user_root=${BAZEL_OUTPUT_USER_ROOT}")
fi

starlark_files() {
  find "${repo_root}" \
    \( -path "${repo_root}/content/drafts" -o -path "${repo_root}/target" -o -path "${repo_root}/bazel-*" -o -path "${repo_root}/.cache" -o -path "${repo_root}/node_modules" -o -path "${repo_root}/.pnpm-store" \) -prune \
    -o \( -name 'BUILD.bazel' -o -name 'MODULE.bazel' -o -name '*.bzl' \) -print
}

text_files() {
  find "${repo_root}" \
    \( -path "${repo_root}/content/drafts" -o -path "${repo_root}/target" -o -path "${repo_root}/bazel-*" -o -path "${repo_root}/.cache" -o -path "${repo_root}/node_modules" -o -path "${repo_root}/.pnpm-store" -o -path "${repo_root}/.git" \) -prune \
    -o -type f -print
}

toml_files() {
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    git ls-files '*.toml' | while IFS= read -r path; do
      printf '%s/%s\n' "${repo_root}" "${path}"
    done
  else
    find "${repo_root}" \
      \( -path "${repo_root}/content/drafts" -o -path "${repo_root}/target" -o -path "${repo_root}/bazel-*" -o -path "${repo_root}/.cache" -o -path "${repo_root}/node_modules" -o -path "${repo_root}/.pnpm-store" \) -prune \
      -o -name '*.toml' -type f -print
  fi
}
