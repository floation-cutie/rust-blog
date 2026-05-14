#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/hook_runtime.sh"

cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
