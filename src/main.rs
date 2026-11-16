#![no_std]
#![no_main]

use core::panic::PanicInfo;
use pic32cm6408pl10_hal::{
    Peripherals,
    port::{PORT, PortDirection, PortPin},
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

#[unsafe(no_mangle)]
extern "C" fn main() {
    // SAFETY: Peripherals::steal() is only called here.
    let mut peripherals = unsafe { Peripherals::steal() };

    let mut toggle: bool = false;
    loop {
        toggle = !toggle;
        set_led0(&mut peripherals.port, toggle);
        delay_1s(&mut peripherals.sys_tick);
    }
}

pub fn delay_1s(sys_tick: &mut SysTick) {
    // Main clock is at 4MHz
    sys_tick.init(4_000_000, true);
    while !sys_tick.has_counted_to_zero() {
        wait_for_interrupt();
    }
    // Stop the timer
    sys_tick.write_control(false, false);
}

fn wait_for_interrupt() {
    unsafe { core::arch::asm!("WFI") }
}
