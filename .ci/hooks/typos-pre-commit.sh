#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/hook_runtime.sh"

typos --write-changes
