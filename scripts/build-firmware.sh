#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
ram_kib=${1:-256}
heap_kib=${2:-128}

cd "$repo"
test -f vectors/square/vk.bin || bash scripts/generate-vectors.sh

export ZKMCU_RAM_KIB="$ram_kib"
export ZKMCU_HEAP_KIB="$heap_kib"
cargo build --release -p cortex-m4-verifier --target thumbv7em-none-eabi

source_elf=target/thumbv7em-none-eabi/release/cortex-m4-verifier
output_elf="target/firmware-${ram_kib}k-heap${heap_kib}k.elf"
cp "$source_elf" "$output_elf"
echo "$output_elf"

