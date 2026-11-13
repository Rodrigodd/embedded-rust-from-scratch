#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic_handler(_: &PanicInfo) -> ! {
    loop {}
}

core::arch::global_asm! {
    r#"
/* Declare `_start` label as an externally visible symbol */
.global _start

/* specifies that the symbol `_start` points to a thumb instruction */
.thumb_func

/* our _start routine */
_start:

/* zero .bss section */
.Lzero_bss:
    /* load a value 0 and pointers to the start and end of bss in registers */
    movs r0, #0
    ldr r1, =bss_start
    ldr r2, =bss_end

.Lzero_bss_loop:
    /* if r1 is at bss_end, stop the loop and proceed to copy .data */
    cmp r1, r2
    bcs .Lcopy_data

    /* store a 32bit 0 at r1 address */
    str r0, [r1]
    /* increment r1 by 4, then loop */
    adds r1, #4
    b .Lzero_bss_loop

/* copy .data from load address to RAM */
.Lcopy_data:
    /* load pointers to the start and end of .data in FLASH and RAM */
    ldr r0, =load_data_start
    ldr r1, =data_start
    ldr r2, =data_end

.Lcopy_data_loop:
    /* if r1 is at data_end, stop the loop and proceed to call main */
    cmp r1, r2
    bcs .Lcall_main

    /* load a 32bit value from r0 address, and store it at r1 address */
    ldr r3, [r0]
    str r3, [r1]
    /* increment r0 and r1 by 4, then loop */
    adds r0, #4
    adds r1, #4
    b .Lcopy_data_loop

/* call the main function. */
.Lcall_main:
    /* main has no arguments, so no setup required */
    bl main

/* if main returns, just run an infinite loop */
.Lhang:
    b .Lhang
    "#
}

/// SAFETY: must only be accessed if holding `&mut PORT`.
const DIR01: *mut u32 = 0x41000080 as *mut u32;
/// SAFETY: must only be accessed if holding `&mut PORT`.
const OUT01: *mut u32 = 0x41000090 as *mut u32;

/// Set LED0 On or Off.
fn set_led0(_port: &mut PORT, on: bool) {
    // SAFETY: we have an exclusive reference to `PORT`
    // so it is safe to access PORT registers.
    unsafe {
        let dir = DIR01.read_volatile();
        DIR01.write_volatile(dir | (1 << 2));

        let mut out = OUT01.read_volatile();
        // LED0 turns on when the pin output is low.
        if on {
            out &= !(1 << 2);
        } else {
            out |= 1 << 2;
        }
        OUT01.write_volatile(out);
    }
}

mod port;
use crate::port::PORT;

// Declare the `main` function the code above calls into.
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
