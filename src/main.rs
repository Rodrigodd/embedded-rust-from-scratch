#![no_std]
#![no_main]

use core::panic::PanicInfo;
use pic32cm6408pl10_hal::{
    Peripherals,
    port::{PORT, PortDirection, PortPin, PortPinConfig},
    systick::SysTick,
};

#[panic_handler]
fn panic_handler(_: &PanicInfo) -> ! {
    loop {}
}

const LED0: PortPin = PortPin::PB02;

/// Set LED0 On or Off.
fn set_led0(port: &mut PORT, on: bool) {
    port.set_pin_direction(LED0, PortDirection::Output);
    // LED0 turns on when the pin output is low.
    port.set_pin_output(LED0, !on);
}

// Low level means pressed
const SW0: PortPin = PortPin::PB03;

#[unsafe(no_mangle)]
extern "C" fn main() {
    // SAFETY: Peripherals::steal() is only called here.
    let mut peripherals = unsafe { Peripherals::steal() };

    let port = &mut peripherals.port;
    let sys_tick = &mut peripherals.sys_tick;

    // Config SW0
    port.set_pin_direction(SW0, PortDirection::Input);
    port.set_pin_config(
        SW0,
        PortPinConfig {
            peripheral_multiplexer: false,
            input_buffer_enable: true,
            pull_enable: true,
            slew_rate_limit: false,
        },
    );
    port.set_pin_output(SW0, true);

    let mut toggle: bool = false;
    loop {
        toggle = !toggle;
        set_led0(port, toggle);
        if !port.read_pin(SW0) {
            delay(sys_tick, 100);
        } else {
            delay(sys_tick, 1000);
        }
    }
}

pub fn delay(sys_tick: &mut SysTick, ms: u32) {
    // Main clock is at 4MHz
    sys_tick.init(ms * 4_000, true);
    while !sys_tick.has_counted_to_zero() {
        wait_for_interrupt();
    }
    // Stop the timer
    sys_tick.write_control(false, false);
}

fn wait_for_interrupt() {
    unsafe { core::arch::asm!("WFI") }
}
