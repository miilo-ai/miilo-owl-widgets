#!/usr/bin/env bash
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
source "$root/tools/linux-target.sh"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$root/helper/Cargo.toml" | head -1)
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
tar -xzf "$root/dist/miilo-owl-widgets-$version-linux-$linux_arch.tar.gz" -C "$stage"
node "$root/tools/test-local-import-package.cjs" "$stage/bin/linux-$linux_arch/miilo-owl"
