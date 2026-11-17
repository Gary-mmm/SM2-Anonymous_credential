#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo"

echo "collected_at=$(date --iso-8601=seconds)"
echo "pwd=$PWD"
echo "--- os ---"
cat /etc/os-release
uname -a
echo "--- memory ---"
free -h
echo "--- tools ---"
rustc --version --verbose
cargo --version --verbose
qemu-system-arm --version
git --version
size --version | head -n 1
echo "--- rust targets ---"
rustup target list --installed
echo "--- git ---"
git status --short --branch
git rev-parse HEAD 2>/dev/null || echo "git_commit=UNBORN"
git remote -v || true
echo "--- locked dependencies ---"
cargo tree --locked

