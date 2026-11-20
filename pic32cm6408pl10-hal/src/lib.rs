#![no_std]

use crate::{eic::EIC, mclk::MCLK, nvic::NVIC, port::PORT, systick::SysTick};

pub mod critical_section;
pub mod eic;
pub mod mclk;
pub mod nvic;
pub mod port;
pub mod systick;

/// Interface for all Peripherals.
pub struct Peripherals {
    pub port: PORT,
    pub sys_tick: SysTick,
    pub mclk: MCLK,
    pub eic: EIC,
    pub nvic: NVIC,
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
            mclk: unsafe { MCLK::steal() },
            eic: unsafe { EIC::steal() },
            nvic: unsafe { NVIC::steal() },
        }
    }
}

// We declare an extern symbol for each exception handler
unsafe extern "C" {
    // See Table B1-3 of "ARMv6-M Architecture Reference Manual"
    fn Reset();
    fn NMI();
    fn HardFault();
    fn SVCall();
    fn PendSV();
    fn SysTick();

    // See Table 4-3 of PIC32CM6408PL10048 Data Sheet
    fn SYSTEM();
    fn WDT();
    fn RTC();
    fn EIC();
    fn NVMCTRL();
    fn DMAC();
    fn EVSYS();
    fn SERCOM0();
    fn SERCOM1();
    fn TC0();
    fn TC1();
    fn TC2();
    fn TCC0();
    fn ADC0();
    fn AC();

}

// A `fn()` is non-nullable, create a union that allows NULL.
#[repr(C)]
pub union Vector {
    handle: unsafe extern "C" fn(),
    reserved: u32,
}

#[used]
#[unsafe(link_section = ".vector_table.handlers")]
pub static VECTOR_TABLE: [Vector; 47] = [
    // See Table B1-3 of "ARMv6-M Architecture Reference Manual"
    Vector { handle: Reset },
    Vector { handle: NMI },
    Vector { handle: HardFault },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { handle: SVCall },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { handle: PendSV },
    Vector { handle: SysTick },
    // See Table 4-3 of PIC32CM6408PL10048 Data Sheet
    Vector { handle: SYSTEM },
    Vector { handle: WDT },
    Vector { handle: RTC },
    Vector { handle: EIC },
    Vector { handle: NVMCTRL },
    Vector { handle: DMAC },
    Vector { handle: EVSYS },
    Vector { handle: SERCOM0 },
    Vector { handle: SERCOM1 },
    Vector { handle: TC0 },
    Vector { handle: TC1 },
    Vector { handle: TC2 },
    Vector { handle: TCC0 },
    Vector { handle: ADC0 },
    Vector { handle: AC },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
];

#[unsafe(export_name = "DefaultExceptionHandler")]
unsafe extern "C" fn default_exception_handler() {}

core::arch::global_asm! {
    r#"
/* Declare `Reset` label as an externally visible symbol */
.global Reset

/* specifies that the symbol `Reset` points to a thumb instruction */
.thumb_func

/* our Reset routine */
Reset:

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
