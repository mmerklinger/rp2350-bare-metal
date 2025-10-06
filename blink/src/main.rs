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

// IO - User Bank
const IO_BANK0_BASE: u32 = 0x4002_8000;
const GPIO25_CTRL: *mut u32 = (IO_BANK0_BASE + 0xcc) as *mut u32;

// SIO
const SIO_BASE: u32 = 0xd000_0000;
const GPIO_OE_SET: *mut u32 = (SIO_BASE + 0x38) as *mut u32;
const GPIO_OUT_SET: *mut u32 = (SIO_BASE + 0x18) as *mut u32;
const GPIO_OUT_XOR: *mut u32 = (SIO_BASE + 0x28) as *mut u32;

// Pad Control - User Bank
const PADS_BANK0_BASE: u32 = 0x4003_8000;
const GPIO25: *mut u32 = (PADS_BANK0_BASE + 0x68) as *mut u32;

fn delay(cycles: u32) {
    for _ in 0..cycles {
        cortex_m::asm::nop();
    }
}

#[entry]
fn main() -> ! {
    unsafe {
        // Remove reset from IO Bank 0 and Pads Bank 0
        let mask = 0x240;
        let mut register: u32 = core::ptr::read_volatile(RESET_CTRL);
        register = register & !mask;
        core::ptr::write_volatile(RESET_CTRL, register);
        while (core::ptr::read_volatile(RESET_DONE) & mask) != mask {}

        // Set GPIO 25 to be controlled by SIO
        core::ptr::write_volatile(GPIO25_CTRL, 0x5);

        // Set SIO on GPIO 25 as output
        core::ptr::write_volatile(GPIO_OE_SET, 0x200_0000);

        // Remove pad isolation for GPIO 25
        core::ptr::write_volatile(GPIO25, 0x16);

        // Set SIO on GPIO 25 to high (LED on)
        core::ptr::write_volatile(GPIO_OUT_SET, 0x200_0000);

        loop {
            delay(25000);
            core::ptr::write_volatile(GPIO_OUT_XOR, 0x200_0000);
        }
    }
}
