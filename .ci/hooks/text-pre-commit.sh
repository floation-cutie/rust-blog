#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/hook_runtime.sh"

while IFS= read -r file; do
  if [[ -f "${file}" ]] && file "${file}" | grep -q 'text'; then
    perl -0pi -e 's/[ \t]+\n/\n/g; s/\r\n/\n/g; s/\r/\n/g; s/\n*\z/\n/' "${file}"
  fi
done < <(text_files)
