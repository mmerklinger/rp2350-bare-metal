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

// XOSC (12MHz on-board crystal oscillator)
const XOSC_BASE: u32 = 0x4004_8000;
const XOSC_CTRL: *mut u32 = (XOSC_BASE + 0x00) as *mut u32;
const XOSC_STATUS: *mut u32 = (XOSC_BASE + 0x04) as *mut u32;
const XOSC_STARTUP: *mut u32 = (XOSC_BASE + 0x0c) as *mut u32;

// ROSC
const ROSC_BASE: u32 = 0x400e_8000;
const ROSC_CTRL: *mut u32 = (ROSC_BASE + 0x00) as *mut u32;

// Clocks
const CLOCKS_BASE: u32 = 0x4001_0000;
const CLK_PERI_CTRL: *mut u32 = (CLOCKS_BASE + 0x48) as *mut u32;
const CLK_REF_CTRL: *mut u32 = (CLOCKS_BASE + 0x30) as *mut u32;

// Subsystem Resets
const RESETS_BASE: u32 = 0x4002_0000;
const RESET_CTRL: *mut u32 = (RESETS_BASE + 0x00) as *mut u32;
const RESET_DONE: *mut u32 = (RESETS_BASE + 0x08) as *mut u32;

// IO - User Bank
const IO_BANK0_BASE: u32 = 0x4002_8000;
const GPIO0_CTRL: *mut u32 = (IO_BANK0_BASE + 0x04) as *mut u32;
const GPIO1_CTRL: *mut u32 = (IO_BANK0_BASE + 0x0c) as *mut u32;

// Pad Control - User Bank
const PADS_BANK0_BASE: u32 = 0x4003_8000;
const GPIO0: *mut u32 = (PADS_BANK0_BASE + 0x04) as *mut u32;
const GPIO1: *mut u32 = (PADS_BANK0_BASE + 0x08) as *mut u32;

// UART0
const UART0_BASE: u32 = 0x4007_0000;
const UART0_DR: *mut u32 = (UART0_BASE + 0x00) as *mut u32;
const UART0_FR: *mut u32 = (UART0_BASE + 0x18) as *mut u32;
const UART0_IBRD: *mut u32 = (UART0_BASE + 0x24) as *mut u32;
const UART0_FBRD: *mut u32 = (UART0_BASE + 0x28) as *mut u32;
const UART0_LCR_H: *mut u32 = (UART0_BASE + 0x2c) as *mut u32;
const UART0_CR: *mut u32 = (UART0_BASE + 0x30) as *mut u32;

fn configure_clock() {
    unsafe {
        // Set XOSC startup delay
        core::ptr::write_volatile(XOSC_STARTUP, 0xc4);

        // Enable XOSC
        core::ptr::write_volatile(XOSC_CTRL, 0xfa_baa0);

        // Wait for XOSC to be stable
        let xosc_stable_mask = 0x8000_0000;
        while (core::ptr::read_volatile(XOSC_STATUS) & xosc_stable_mask) != xosc_stable_mask {}

        // Set reference clock to XOSC
        // CLK_SYS and CLK_PERI run from CLK_REF
        core::ptr::write_volatile(CLK_REF_CTRL, 0x2);

        // Enable peripheral clock
        core::ptr::write_volatile(CLK_PERI_CTRL, 0x800);

        // Wait for CLK_PERI to be ready
        let clk_peri_stable_mask = 0x1000_0000;
        while (core::ptr::read_volatile(CLK_PERI_CTRL) & clk_peri_stable_mask)
            != clk_peri_stable_mask
        {}

        // Disable ROSC
        core::ptr::write_volatile(ROSC_CTRL, 0xd1_eaa0);
    }
}

fn configure_reset() {
    unsafe {
        // Remove reset from IO Bank 0 and UART0
        let mask = 0x400_0040;
        let mut register: u32 = core::ptr::read_volatile(RESET_CTRL);
        register = register & !mask;
        core::ptr::write_volatile(RESET_CTRL, register);
        while (core::ptr::read_volatile(RESET_DONE) & mask) != mask {}
    }
}

fn configure_uart() {
    unsafe {
        // Disable UART before configuration
        core::ptr::write_volatile(UART0_CR, 0);

        // Set baud rate (assuming 12 MHz xosc clock, 115200 baud (115.2 KBd)
        // IBRD = int(12 * 10^6 / (16 * 115200)) = int(6.510) = 6
        // FBRD = int(0.510 * 64 + 0.5) = 33
        core::ptr::write_volatile(UART0_IBRD, 6);
        core::ptr::write_volatile(UART0_FBRD, 33);

        // 8 data bits, 1 stop bit, no parity, FIFO enabled
        core::ptr::write_volatile(UART0_LCR_H, 0x70);

        // Enable UART, transmit and receive
        core::ptr::write_volatile(UART0_CR, 0x301);
    }
}

fn configure_gpio() {
    unsafe {
        // Configure GPIO 0 and 1 for UART
        core::ptr::write_volatile(GPIO0_CTRL, 0x2);
        core::ptr::write_volatile(GPIO1_CTRL, 0x2);

        // Remove pad isolation
        core::ptr::write_volatile(GPIO0, 0x16);
        core::ptr::write_volatile(GPIO1, 0x16);
    }
}

#[entry]
fn main() -> ! {
    unsafe {
        configure_clock();
        configure_reset();
        configure_gpio();
        configure_uart();

        let text = "Hello World!".chars();
        for i in text {
            while (core::ptr::read_volatile(UART0_FR) & (1 << 5)) == 1 {}
            core::ptr::write_volatile(UART0_DR, i as u32);
        }
    }

    loop {
        cortex_m::asm::nop();
    }
}
