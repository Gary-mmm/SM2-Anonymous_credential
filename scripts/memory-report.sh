#!/usr/bin/env bash
set -euo pipefail

elf=${1:?usage: memory-report.sh FIRMWARE_ELF}

echo "elf=$elf"
echo "elf_sha256=$(sha256sum "$elf" | awk '{print $1}')"
echo "--- size -A (raw section evidence) ---"
size -A "$elf"
echo "--- derived non-overlapping RAM categories ---"
size -A "$elf" | awk '
  $1 == ".data" || $1 == ".bss" || $1 == ".uninit" { static_ram += $2 }
  $1 == ".heap" { heap_capacity += $2 }
  END {
    printf "static_ram_excluding_heap_bytes=%d\n", static_ram
    printf "heap_capacity_section_bytes=%d\n", heap_capacity
    print "stack_high_water_bytes=see QEMU run log"
    print "heap_peak_arena_used_bytes=see QEMU run log"
    print "heap_peak_requested_bytes=see QEMU run log"
    print "note=heap_peak_arena_used_bytes is TLSF capacity minus free payload and includes allocator overhead/alignment/fragmentation"
    print "note=heap_peak_requested_bytes counts live requested payload only and is retained as a lower-bound cross-check"
    print "note=do not add the heap arena twice; .heap is excluded from static_ram_excluding_heap_bytes"
  }'

