#![no_main]
#![no_std]

use cortex_m_rt::entry;
use panic_halt as _;

#[unsafe(link_section = ".start_block")]
#[used]
pub static METADATA_BLOCK: [u8; 20] = [
    0xd3, 0xde, 0xff, 0xff,
    0x42, 0x01, 0x21, 0x10,
    0xff, 0x01, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x79, 0x35, 0x12, 0xab,
];

// Subsystem Resets
const RESETS_BASE: u32 = 0x4002_0000;
const RESET_CTRL: *mut u32 = (RESETS_BASE + 0x00) as *mut u32;
const RESET_DONE: *mut u32 = (RESETS_BASE + 0x08) as *mut u32;

// TRNG
const TRNG_BASE: u32 = 0x400f_0000;
const TRNG_RND_SOURCE_ENABLE: *mut u32 = (TRNG_BASE + 0x12c) as *mut u32;
const TRNG_RNG_ISR: *mut u32 = (TRNG_BASE + 0x104) as *mut u32;
const TRNG_EHR_DATA_0: *mut u32 = (TRNG_BASE + 0x114) as *mut u32;
const TRNG_EHR_DATA_1: *mut u32 = (TRNG_BASE + 0x118) as *mut u32;
const TRNG_EHR_DATA_2: *mut u32 = (TRNG_BASE + 0x11c) as *mut u32;
const TRNG_EHR_DATA_3: *mut u32 = (TRNG_BASE + 0x120) as *mut u32;
const TRNG_EHR_DATA_4: *mut u32 = (TRNG_BASE + 0x128) as *mut u32;

#[entry]
fn main() -> ! {
    unsafe {
        // Remove reset from TRNG
        let mask = 0x200_0000;
        let mut register: u32 = core::ptr::read_volatile(RESET_CTRL);
        register = register & !mask;
        core::ptr::write_volatile(RESET_CTRL, register);
        while (core::ptr::read_volatile(RESET_DONE) & mask) != mask {}

        // Enable TRNG
        core::ptr::write_volatile(TRNG_RND_SOURCE_ENABLE, 0x1);

        // Check if generation was successful
        // TODO Handle error case
        while core::ptr::read_volatile(TRNG_RNG_ISR) == 0 {}

        // Read the results from EHR_DATA[0]
        // Reading EHR_DATA[4] will automatically clear the registers
        let mut results: [u32; 5] = [0; 5];
        results[0] = core::ptr::read_volatile(TRNG_EHR_DATA_0);
        results[1] = core::ptr::read_volatile(TRNG_EHR_DATA_1);
        results[2] = core::ptr::read_volatile(TRNG_EHR_DATA_2);
        results[3] = core::ptr::read_volatile(TRNG_EHR_DATA_3);
        results[4] = core::ptr::read_volatile(TRNG_EHR_DATA_4);

        // Disable TRNG
        core::ptr::write_volatile(TRNG_RND_SOURCE_ENABLE, 0x0);
    }

    loop {
        cortex_m::asm::nop();
    }
}
