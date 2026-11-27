#!/usr/bin/env bash
# Check that the vendored libtexprintf source is not modified from
# original.
set -euo pipefail

cd "$(dirname "$0")/../vendor/libtexprintf"
if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c SHA256SUMS
else
    shasum -a 256 -c SHA256SUMS
fi
