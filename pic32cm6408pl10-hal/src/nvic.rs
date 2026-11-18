pub struct NVIC(());
impl NVIC {
    /// Create a new `NVIC`.
    ///
    /// # Safety
    ///
    /// This method should only be called if no other instance of `NVIC`
    /// exists.
    pub unsafe fn steal() -> Self {
        Self(())
    }

    /// SAFETY: The return pointer points to MMIO, therefore the pointer (and
    /// any derivative) can never be cast to a reference, and only volatile
    /// reads and writes are allowed on it.
    fn ptr(&mut self) -> *mut NVICRegisterBlock {
        0xE000E100 as *mut NVICRegisterBlock
    }

    pub fn enable_interrupt(&mut self, interrupt: NvicInterrupt, enable: bool) {
        if enable {
            unsafe {
                let reg = &raw mut (*self.ptr()).nvic_iser;
                reg.write_volatile(1u32 << interrupt as u8);
            }
        } else {
            unsafe {
                let reg = &raw mut (*self.ptr()).nvic_icer;
                reg.write_volatile(1u32 << interrupt as u8);
            }
        }
    }

    /// Clear pending interrupt
    pub fn clear_interrupt(&mut self, interrupt: NvicInterrupt) {
        unsafe {
            let reg = &raw mut (*self.ptr()).nvic_icpr;
            reg.write_volatile(1u32 << interrupt as u8);
        }
    }
}

#[repr(C)]
// See Table B3-18 in "ARMv6-M Architecture Reference Manual"
struct NVICRegisterBlock {
    nvic_iser: u32,
    _reserved: [u8; 0x7c],
    nvic_icer: u32,
    _reserved2: [u8; 0x7c],
    nvic_ispr: u32,
    _reserved3: [u8; 0x7c],
    nvic_icpr: u32,
    _reserved4: [u8; 0x17c],
    nvic_ipr: [u32; 8],
    _reserved5: [u8; 124],
}

// See Table 4-3 of PIC32CM6408PL10048 Data Sheet
#[repr(u8)]
pub enum NvicInterrupt {
    System,
    Wdt,
    Rtc,
    Eic,
    Nvmctrl,
    Dmac,
    Evsys,
    Sercom0,
    Sercom1,
    Tc0,
    Tc1,
    Tc2,
    Tcc0,
    Adc0,
    Ac,
}
