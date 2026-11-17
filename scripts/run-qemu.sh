#!/usr/bin/env bash
set -euo pipefail

elf=${1:?usage: run-qemu.sh FIRMWARE_ELF}
qemu-system-arm \
  -M mps2-an386 \
  -cpu cortex-m4 \
  -nographic \
  -monitor none \
  -serial none \
  -semihosting-config enable=on,target=native \
  -kernel "$elf"

