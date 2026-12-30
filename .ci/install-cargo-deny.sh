#!/usr/bin/env bash
set -euo pipefail

# CI and nightly must parse deny.toml with the same cargo-deny release.
version=0.22.2
if [[ "$(cargo-deny --version 2>/dev/null)" != "cargo-deny $version" ]]; then
  cargo install cargo-deny --version "=$version" --locked --force
fi

actual="$(cargo deny --version)"
echo "$actual"
[[ "$actual" == "cargo-deny $version" ]]
