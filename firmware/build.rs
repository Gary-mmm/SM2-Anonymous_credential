use std::env;
use std::fs;
use std::path::PathBuf;

fn positive_kib(name: &str, default: usize) -> usize {
    let value = env::var(name)
        .ok()
        .map(|text| {
            text.parse::<usize>()
                .expect("memory setting must be an integer")
        })
        .unwrap_or(default);
    assert!(value > 0, "{name} must be positive");
    value
}

fn main() {
    let ram_kib = positive_kib("ZKMCU_RAM_KIB", 256);
    let heap_kib = positive_kib("ZKMCU_HEAP_KIB", 128);
    assert!(
        heap_kib < ram_kib,
        "heap must leave room for static data and stack"
    );

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    fs::write(
        out.join("memory.x"),
        format!(
            "MEMORY {{\n  FLASH : ORIGIN = 0x00000000, LENGTH = 16M\n  RAM : ORIGIN = 0x20000000, LENGTH = {ram_kib}K\n}}\n_stack_start = ORIGIN(RAM) + LENGTH(RAM);\n"
        ),
    )
    .expect("write generated memory.x");
    fs::write(
        out.join("heap.x"),
        "SECTIONS\n{\n  .heap (NOLOAD) : ALIGN(8)\n  {\n    __heap_start = .;\n    KEEP(*(.heap .heap.*));\n    __heap_end = .;\n  } > RAM\n}\nINSERT AFTER .uninit;\n",
    )
    .expect("write generated heap.x");
    fs::write(
        out.join("memory_config.rs"),
        format!(
            "pub const RAM_KIB: usize = {ram_kib};\npub const HEAP_SIZE: usize = {heap_bytes};\n",
            heap_bytes = heap_kib * 1024
        ),
    )
    .expect("write generated Rust constants");

    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rustc-link-arg=-Theap.x");
    println!("cargo:rerun-if-env-changed=ZKMCU_RAM_KIB");
    println!("cargo:rerun-if-env-changed=ZKMCU_HEAP_KIB");
}
