#!/bin/sh
# Verifies that the vendored libtexprintf files still match the checksums
# recorded in vendor/libtexprintf/SHA256SUMS (i.e. they are unmodified).
set -eu

cd "$(dirname "$0")/../vendor/libtexprintf"
if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c SHA256SUMS
else
    shasum -a 256 -c SHA256SUMS
fi
