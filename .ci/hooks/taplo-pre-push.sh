#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/hook_runtime.sh"

TAPLO="${TAPLO:-taplo}"

if command -v "${TAPLO}" >/dev/null 2>&1; then
  files=()
  while IFS= read -r file; do files+=("$file"); done < <(toml_files)
  if ((${#files[@]} > 0)); then
    "${TAPLO}" fmt --check "${files[@]}"
  fi
else
  echo "WARN: taplo not found; skipping TOML format check"
fi
