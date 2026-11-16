#![no_std]

use crate::{port::PORT, systick::SysTick};

pub mod port;
pub mod systick;

/// Interface for all Peripherals.
pub struct Peripherals {
    pub port: PORT,
    pub sys_tick: SysTick,
}
impl Peripherals {
    /// Create a new `Peripherals`.
    ///
    /// # Safety
    ///
    /// This method should only be called once.
    pub unsafe fn steal() -> Self {
        Self {
            port: unsafe { PORT::steal() },
            sys_tick: unsafe { SysTick::steal() },
        }
    }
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
