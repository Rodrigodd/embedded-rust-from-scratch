#![no_std]
#![no_main]

use core::{
    panic::PanicInfo,
    sync::atomic::{AtomicBool, Ordering},
};
use pic32cm6408pl10_hal::{
    Peripherals,
    eic::{EIC, EicSensing},
    mclk::{MCLK, MclkPeripheral},
    nvic::{NVIC, NvicInterrupt},
    port::{PORT, PortDirection, PortPin, PortPinConfig},
    systick::SysTick,
};

#[panic_handler]
fn panic_handler(_: &PanicInfo) -> ! {
    loop {}
}

static BUTTON_DOWN: AtomicBool = AtomicBool::new(false);

#[unsafe(export_name = "EIC")]
extern "C" fn eic_interrupt_handler() {
    let extint = SW0.extint().unwrap();

    // calling `EIC::steal()` here is unsound!
    let mut eic = unsafe { EIC::steal() };

    eic.enable(false);
    let (_, sense) = eic.get_extint_config(extint);
    if sense == EicSensing::High {
        eic.set_extint_config(extint, false, EicSensing::Low);
        BUTTON_DOWN.store(false, Ordering::Relaxed);
    } else {
        eic.set_extint_config(extint, false, EicSensing::High);
        BUTTON_DOWN.store(true, Ordering::Relaxed);
    }
    eic.clear_interrupt(extint);
    eic.enable(true);
}

#[unsafe(export_name = "HardFault")]
extern "C" fn hard_fault_handler() {
    // SAFETY: we are in hard fault, who cares
    unsafe {
        let mut port = PORT::steal();
        let mut sys_tick = SysTick::steal();
        let mut toggle = false;
        loop {
            toggle = !toggle;
            set_led0(&mut port, toggle);
            delay(&mut sys_tick, 60);
        }
    }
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

fn config_sw0_interrupt(
    port: &mut PORT,
    mclk: &mut MCLK,
    eic: &mut EIC,
    nvic: &mut NVIC,
) {
    // config SW0 as pull-up input, connected to EXTINT[3].
    port.set_pin_direction(SW0, PortDirection::Input);
    port.set_pin_mux(SW0, 0);
    port.set_pin_config(
        SW0,
        PortPinConfig {
            peripheral_multiplexer: true,
            input_buffer_enable: true,
            pull_enable: true,
            slew_rate_limit: false,
        },
    );
    port.set_pin_output(SW0, true);

    // enable EIC clock
    mclk.enable_peripheral_clock(MclkPeripheral::EicApb, true);

    let extint = SW0.extint().unwrap();
    eic.set_extint_config(extint, false, EicSensing::Low);
    eic.enable_interrupt(extint, true);
    eic.enable(true);

    nvic.enable_interrupt(NvicInterrupt::Eic, true);
}

#[unsafe(no_mangle)]
extern "C" fn main() {
    // SAFETY: Peripherals::steal() is only called here.
    let mut peripherals = unsafe { Peripherals::steal() };

    let sys_tick = &mut peripherals.sys_tick;
    let port = &mut peripherals.port;
    let mclk = &mut peripherals.mclk;
    let eic = &mut peripherals.eic;
    let nvic = &mut peripherals.nvic;

    config_sw0_interrupt(port, mclk, eic, nvic);

    let mut toggle: bool = false;
    loop {
        toggle = !toggle;
        set_led0(port, toggle);
        let flag = BUTTON_DOWN.load(Ordering::Relaxed);
        let ms = if flag { 100 } else { 1000 };

        // Main clock is at 4MHz
        sys_tick.init(ms * 4_000, true);
        let mut new_flag = flag;
        while !sys_tick.has_counted_to_zero() && flag == new_flag {
            wait_for_interrupt();
            new_flag = BUTTON_DOWN.load(Ordering::Relaxed);
        }

        // Stop the timer
        sys_tick.write_control(false, false);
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
