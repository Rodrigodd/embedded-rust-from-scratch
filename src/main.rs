#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[used]
#[unsafe(no_mangle)]
static mut ZEROS: [u8; 256] = [0; 256];

#[used]
#[unsafe(no_mangle)]
static mut STRING_PTR: &str = "This is a string";

#[panic_handler]
fn panic_handler(_: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
#[allow(clippy::empty_loop)]
fn _start() {
    loop {}
}
