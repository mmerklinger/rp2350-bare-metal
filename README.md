# RP2350 bare metal

This repository contains a few bare metal examples for the Raspberry RP2350.
These examples were developed on the Raspberry Pi Pico 2 but are possibly applicable for other boards using the RP2350 too.
The examples are written in Rust and contain intentionally as few dependencies as possible.

## Examples

| Example                | Description                                          |
| ---------------------- | ---------------------------------------------------- |
| [Blink](blink/)        | Blinks the onboard LED connected to GPIO 25.         |
| [Serial](serial_uart/) | Sends the string "Hello World!" over serial (UART0). |
| [Trng](trng/)          | Fetches random numbers from the ARM TRNG.            |
