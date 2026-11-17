#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
ram_kib=${1:-256}
heap_kib=${2:-128}
stamp=$(date +%Y%m%d-%H%M%S)
result_dir="$repo/results/${stamp}-${ram_kib}k-heap${heap_kib}k"
mkdir -p "$result_dir"

cd "$repo"
bash scripts/collect-env.sh >"$result_dir/environment.txt" 2>&1
bash scripts/generate-vectors.sh >"$result_dir/vector-generation.log" 2>&1
cp vectors/square/manifest.txt "$result_dir/vector-manifest.txt"

bash scripts/build-firmware.sh "$ram_kib" "$heap_kib" >"$result_dir/build.log" 2>&1
elf="target/firmware-${ram_kib}k-heap${heap_kib}k.elf"
cp "$elf" "$result_dir/firmware.elf"
bash scripts/memory-report.sh "$elf" >"$result_dir/memory-report.txt" 2>&1

for run in 1 2 3; do
  bash scripts/run-qemu.sh "$elf" >"$result_dir/qemu-run-${run}.log" 2>&1
  grep -q '^CASE valid result=Ok(true) expected=Ok(true)$' "$result_dir/qemu-run-${run}.log"
  grep -q '^CASE wrong_public result=Ok(false) expected=Ok(false)$' "$result_dir/qemu-run-${run}.log"
  grep -q '^CASE invalid_encoding result=Err(InvalidFq) expected=Err(InvalidFq)$' "$result_dir/qemu-run-${run}.log"
  grep -q '^SUMMARY passed=true$' "$result_dir/qemu-run-${run}.log"
done

sha256sum "$result_dir"/* >"$result_dir/SHA256SUMS.txt"
echo "$result_dir"

