#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/hook_runtime.sh"

if command -v taplo >/dev/null 2>&1; then
  mapfile -t files < <(toml_files)
  if ((${#files[@]} > 0)); then
    taplo fmt --check "${files[@]}"
  fi
else
  echo "WARN: taplo not found; skipping TOML format check"
fi
