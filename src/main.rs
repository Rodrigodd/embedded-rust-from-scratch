#![no_std]
#![no_main]

use core::panic::PanicInfo;
use pic32cm6408pl10_hal::port::{PORT, PortDirection, PortPin};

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
    // SAFETY: PORT::steal() is only called here.
    let mut port = unsafe { PORT::steal() };

    let mut toggle: bool = false;
    loop {
        toggle = !toggle;
        set_led0(&mut port, toggle);
        delay_1s();
    }
}

pub fn delay_1s() {
    // count down 1.3 million times at 4MHz, 3 cycles per iteration, which
    // equals to 1 second.
    let count: u32 = 1_333_333;

    // for instruction cycle counts, see:
    // Cortex-M0+ Technical Reference Manual, Table 3-1
    unsafe {
        core::arch::asm!(
            "2:",
            "subs {count}, #1", // 1 cycle
            "bne 2b", // 2 cycles if taken, 1 otherwise
            count = inout(reg) count => _,
            options(nomem, nostack),
        );
    }
}
