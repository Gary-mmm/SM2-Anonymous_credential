#![no_main]
#![no_std]

use core::alloc::{GlobalAlloc, Layout};
use core::arch::asm;
use core::panic::PanicInfo;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};

use cortex_m_rt::entry;
use cortex_m_semihosting::{debug, hprintln};
use embedded_alloc::TlsfHeap;

include!(concat!(env!("OUT_DIR"), "/memory_config.rs"));

const STACK_CANARY: u8 = 0xa5;
const STACK_GUARD: usize = 512;

const VK: &[u8] = include_bytes!("../../vectors/square/vk.bin");
const PROOF: &[u8] = include_bytes!("../../vectors/square/proof.bin");
const PUBLIC_9: &[u8] = include_bytes!("../../vectors/square/public-9.bin");
const PUBLIC_10: &[u8] = include_bytes!("../../vectors/square/public-10.bin");
const PROOF_INVALID: &[u8] = include_bytes!("../../vectors/square/proof-invalid.bin");

struct TrackingHeap {
    inner: TlsfHeap,
    live_requested: AtomicUsize,
    peak_requested: AtomicUsize,
    peak_arena_used: AtomicUsize,
}

impl TrackingHeap {
    const fn empty() -> Self {
        Self {
            inner: TlsfHeap::empty(),
            live_requested: AtomicUsize::new(0),
            peak_requested: AtomicUsize::new(0),
            peak_arena_used: AtomicUsize::new(0),
        }
    }

    unsafe fn init(&self, start: usize, size: usize) {
        self.inner.init(start, size);
    }

    fn update_peak(peak_counter: &AtomicUsize, value: usize) {
        let mut peak = peak_counter.load(Ordering::SeqCst);
        while value > peak {
            match peak_counter.compare_exchange_weak(
                peak,
                value,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(actual) => peak = actual,
            }
        }
    }

    fn account_alloc(&self, size: usize) {
        let live = self.live_requested.fetch_add(size, Ordering::SeqCst) + size;
        Self::update_peak(&self.peak_requested, live);
        // embedded-alloc 0.7.0's `used()` double-borrows its internal RefCell.
        // `capacity - free()` is the same documented quantity without that panic.
        Self::update_peak(&self.peak_arena_used, HEAP_SIZE - self.inner.free());
    }
}

unsafe impl GlobalAlloc for TrackingHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let out = GlobalAlloc::alloc(&self.inner, layout);
        if !out.is_null() {
            self.account_alloc(layout.size());
        }
        out
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        GlobalAlloc::dealloc(&self.inner, ptr, layout);
        self.live_requested
            .fetch_sub(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static ALLOCATOR: TrackingHeap = TrackingHeap::empty();

#[link_section = ".heap.storage"]
static mut HEAP_STORAGE: [u8; HEAP_SIZE] = [0; HEAP_SIZE];

extern "C" {
    static __heap_end: u8;
    static _stack_start: u8;
}

struct StackProbe {
    start: usize,
    end: usize,
    stack_top: usize,
}

impl StackProbe {
    unsafe fn install() -> Self {
        let start = ptr::addr_of!(__heap_end) as usize;
        let stack_top = ptr::addr_of!(_stack_start) as usize;
        let sp: usize;
        asm!("mov {}, sp", out(reg) sp, options(nomem, nostack, preserves_flags));
        let end = sp.saturating_sub(STACK_GUARD);
        assert!(end > start, "no room for stack canary");
        ptr::write_bytes(start as *mut u8, STACK_CANARY, end - start);
        Self {
            start,
            end,
            stack_top,
        }
    }

    unsafe fn high_water_bytes(&self) -> usize {
        let mut cursor = self.start;
        while cursor < self.end && ptr::read_volatile(cursor as *const u8) == STACK_CANARY {
            cursor += 1;
        }
        if cursor == self.end {
            self.stack_top - self.end
        } else {
            self.stack_top - cursor
        }
    }
}

#[entry]
fn main() -> ! {
    unsafe {
        let heap_start = ptr::addr_of_mut!(HEAP_STORAGE) as *mut u8 as usize;
        ALLOCATOR.init(heap_start, HEAP_SIZE);
    }

    hprintln!("ZKMCU_PHASE1_BEGIN");
    hprintln!("CONFIG machine=mps2-an386 cpu=cortex-m4 target=thumbv7em-none-eabi");
    hprintln!(
        "CONFIG ram_kib={} heap_capacity_bytes={}",
        RAM_KIB,
        HEAP_SIZE
    );
    hprintln!("INPUT relation=x*x=y x=3 public_y=9 wrong_public_y=10");
    hprintln!(
        "INPUT_BYTES vk={} proof={} public={}",
        VK.len(),
        PROOF.len(),
        PUBLIC_9.len()
    );

    let stack_probe = unsafe { StackProbe::install() };

    let valid = zkmcu_verifier::verify_bytes(VK, PROOF, PUBLIC_9);
    hprintln!("CASE valid result={:?} expected=Ok(true)", valid);

    let wrong_public = zkmcu_verifier::verify_bytes(VK, PROOF, PUBLIC_10);
    hprintln!(
        "CASE wrong_public result={:?} expected=Ok(false)",
        wrong_public
    );

    let invalid_encoding = zkmcu_verifier::verify_bytes(VK, PROOF_INVALID, PUBLIC_9);
    hprintln!(
        "CASE invalid_encoding result={:?} expected=Err(InvalidFq)",
        invalid_encoding
    );

    let heap_peak = ALLOCATOR.peak_requested.load(Ordering::SeqCst);
    let heap_arena_peak = ALLOCATOR.peak_arena_used.load(Ordering::SeqCst);
    let heap_live = ALLOCATOR.live_requested.load(Ordering::SeqCst);
    let stack_high_water = unsafe { stack_probe.high_water_bytes() };
    hprintln!(
        "MEMORY heap_capacity_bytes={} heap_peak_arena_used_bytes={} heap_peak_requested_bytes={} heap_live_requested_bytes={}",
        HEAP_SIZE,
        heap_arena_peak,
        heap_peak,
        heap_live
    );
    hprintln!(
        "MEMORY stack_high_water_bytes={} stack_method=canary stack_guard_bytes={}",
        stack_high_water,
        STACK_GUARD
    );

    let passed = matches!(valid, Ok(true))
        && matches!(wrong_public, Ok(false))
        && matches!(invalid_encoding, Err(zkmcu_verifier::Error::InvalidFq));
    hprintln!("SUMMARY passed={}", passed);
    hprintln!("ZKMCU_PHASE1_END");
    if passed {
        debug::exit(debug::EXIT_SUCCESS);
    } else {
        debug::exit(debug::EXIT_FAILURE);
    }
    loop {
        cortex_m::asm::nop();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    hprintln!("PANIC {:?}", info);
    debug::exit(debug::EXIT_FAILURE);
    loop {
        cortex_m::asm::bkpt();
    }
}
