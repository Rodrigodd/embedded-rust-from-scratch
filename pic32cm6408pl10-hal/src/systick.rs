/// Interface for the SysTick Peripheral.
pub struct SysTick(());
impl SysTick {
    /// Create a new `SysTick`.
    ///
    /// # Safety
    ///
    /// This method should only be called if no other instance of `SysTick`
    /// exists.
    pub unsafe fn steal() -> Self {
        Self(())
    }

    /// SAFETY: The return pointer points to MMIO, therefore the pointer (and
    /// any derivative) can never be cast to a reference, and only volatile
    /// reads and writes are allowed on it.
    fn ptr(&mut self) -> *mut SysTickRegisterBlock {
        0xE000E010 as *mut SysTickRegisterBlock
    }

    /// Initialize the timer to count to 0 every `period` clock cycles, and
    /// optionally enable the SysTick exception.
    pub fn init(&mut self, period: u32, tick_interrupt: bool) {
        self.write_control(false, false);
        // The counter goes from RELOAD to 0, so a period is RELOAD + 1 cycles.
        self.write_reload_value(period - 1);
        self.reset_counter();
        self.read_control();
        self.write_control(true, tick_interrupt);
    }

    /// Read Control and Status Register
    ///
    /// This function reads `SYST_CSR`. Reading this register clears
    /// `COUNTFLAG`.
    pub fn read_control(&mut self) -> u32 {
        unsafe {
            let reg = &raw mut (*self.ptr()).syst_csr;
            reg.read_volatile()
        }
    }

    /// Return true if the counter has counted to 0 at some point since the last
    /// read of `SYST_CSR`
    ///
    /// This function reads `SYST_CSR`.
    pub fn has_counted_to_zero(&mut self) -> bool {
        (self.read_control() & (1 << 16)) != 0
    }

    /// Write the Control and Status Register.
    ///
    /// If `enable` is true, enables the timer counting. If `tick_interrupt` is
    /// true, triggers the SysTick exception on every count to 0.
    pub fn write_control(&mut self, enable: bool, tick_interrupt: bool) {
        unsafe {
            let reg = &raw mut (*self.ptr()).syst_csr;
            reg.write_volatile(
                (1 << 2) | (tick_interrupt as u32) << 1 | (enable as u32),
            )
        }
    }

    /// Write the Reload Value Register.
    ///
    /// `value` should fit in 24 bits.
    pub fn write_reload_value(&mut self, value: u32) {
        unsafe {
            let reg = &raw mut (*self.ptr()).syst_rvr;
            reg.write_volatile(value);
        }
    }

    /// Return the current count.
    pub fn current_count(&mut self) -> u32 {
        unsafe {
            let reg = &raw mut (*self.ptr()).syst_cvr;
            reg.read_volatile()
        }
    }

    /// Resets the Counter to 0.
    pub fn reset_counter(&mut self) {
        unsafe {
            let reg = &raw mut (*self.ptr()).syst_cvr;
            reg.write_volatile(0x0);
        }
    }
}

// See Table B3-13 in "ARMv6-M Architecture Reference Manual"
#[repr(C)]
struct SysTickRegisterBlock {
    /// Control and Status Register (SYST_CSR)
    ///
    /// | Bit(s) | Name | Function |
    /// | --- | ---  | --- |
    /// | 16 | COUNTFLAG | Set to 1 on count to 0. Clear on read. |
    /// | 2 | CLKSOURCE | Always 1. |
    /// | 1 | TICKINT | 1 enables SysTick exception. |
    /// | 0 | ENABLE | 1 enables the counter |
    syst_csr: u32,
    /// Reload Value Register (SYST_RVR)
    ///
    /// | Bit(s) | Name | Function |
    /// | --- | --- | --- |
    /// | 31:24 | Reserved |
    /// | 23:0 | RELOAD | Value loaded in SYST_CVR after reaching 0.
    syst_rvr: u32,
    /// Current Value Register (SYST_CVR)
    ///
    /// | Bit(s) | Name | Function |
    /// | --- | --- | --- |
    /// | 31:24 | Reserved |
    /// | 23:0 | CURRENT | Current counter value |
    syst_cvr: u32,
    /// Calibration Value Register (SYST_CALIB)
    ///
    /// | Bit(s) | Name | Function |
    /// | --- | --- | --- |
    /// | 31 | NOREF | Always 1 - reference clock not implemented |
    /// | 30 | SKEW | Always 1 - calibration value inexact |
    /// | 29:24 | Reserved |
    /// | 23:0 | TENMS | Always 0 - No calibration value provided |
    _syst_calib: u32,
}
