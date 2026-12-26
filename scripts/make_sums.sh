#!/usr/bin/env bash
# Regenerate SHA256SUMS for all tracked files except SHA256SUMS itself and build output.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"
if command -v git >/dev/null 2>&1 && git rev-parse --git-dir >/dev/null 2>&1; then
  files="$(git ls-files | grep -v '^SHA256SUMS$' | LC_ALL=C sort)"
else
  files="$(find . -type f ! -path './.git/*' ! -path '*/target/*' ! -name SHA256SUMS | sed 's|^\./||' | LC_ALL=C sort)"
fi
if command -v sha256sum >/dev/null 2>&1; then
  echo "$files" | xargs sha256sum > SHA256SUMS
else
  echo "$files" | xargs shasum -a 256 > SHA256SUMS
fi
echo "wrote SHA256SUMS ($(wc -l < SHA256SUMS) files)"
