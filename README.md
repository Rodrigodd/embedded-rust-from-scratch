# Embedded Rust from Scratch

This repo contains Rust code targetting a [PIC32CM6408PL10 MCU][mcu], in a [PIC32CM PL10 Curiosity Nano Evaluation Kit]. This project demostrate how to target a ARM microcontroller with zero dependecies besides what Rust itself provides.

The application itself just blinks a LED, and blinks the LED faster if the button is presed.

The code was developped along side my blog's post [Embedded Rust from Scratch].

[devkit]: https://www.microchip.com/en-us/development-tool/ev10p22a
[mcu]: https://www.microchip.com/en-us/product/pic32cm6408pl10048
[Embedded Rust from Scratch]: https://rodrigodd.github.io/2023/09/02/gameroy-jit.html

## Build and Run

To run it, install [Rust] and [probe-rs-tools] and run the following command with the evaluation kit connected via USB:

[Rust]: https://rust-lang.org/tools/install/
[probe-rs-tools]: https://probe.rs/docs/getting-started/installation/

```
cargo flash
```
