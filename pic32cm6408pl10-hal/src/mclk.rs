pub struct MCLK(());
impl MCLK {
    /// Create a new `MCLK`.
    ///
    /// # Safety
    ///
    /// This method should only be called if no other instance of `MCLK`
    /// exists.
    pub unsafe fn steal() -> Self {
        Self(())
    }

    /// SAFETY: The return pointer points to MMIO, therefore the pointer (and
    /// any derivative) can never be cast to a reference, and only volatile
    /// reads and writes are allowed on it.
    fn ptr(&mut self) -> *mut MCLKRegisterBlock {
        0x40000800 as *mut MCLKRegisterBlock
    }

    pub fn enable_peripheral_clock(
        &mut self,
        peripheral: MclkPeripheral,
        enable: bool,
    ) {
        unsafe {
            let p = peripheral as u8;
            let idx = p / 32;
            let bit = p % 32;
            let reg = &raw mut (*self.ptr()).ahbmask;
            let reg = reg.add(idx as usize);
            let value = reg.read_volatile();
            let value = match enable {
                true => value | (1 << bit),
                false => value & !(1 << bit),
            };
            reg.write_volatile(value);
        }
    }
}

#[repr(C)]
struct MCLKRegisterBlock {
    intenclr: u8,
    intenset: u8,
    intflag: u8,
    cpudiv: u8,
    _reserved: [u8; 12],
    ahbmask: u32,
    apbamask: u32,
    apbbmask: u32,
    apbcmask: u32,
}

#[repr(u8)]
pub enum MclkPeripheral {
    ApbaAhb,
    ApbbAhb,
    ApbcAhb,
    DsuAhb,
    HmatrixhsAhb,
    NvmctrlAhb,
    HsramAhb,
    Dmac1Ahb,
    Pac1Ahb = 8,
    BromAhb,
    Pac2Ahb = 32,
    PmApb,
    MclkApb,
    RstcApb,
    OscctrlApb,
    Osc32kctrlApb,
    SupcApb,
    GclkApb,
    WdtApb = 40,
    RtcApb = 41,
    EicApb = 42,
    PortApb = 64,
    DsuApb,
    NvmctrlApb,
    Dmac2Apb,
    MtbApb,
    HmatrixhsApb,
    EvsysApb = 96,
    Sercom0Apb,
    Sercom1Apb,
    Tc0Apb,
    Tc1Apb,
    Tc2Apb,
    Tcc0Apb,
    Adc0Apb,
    AcApb = 104,
    CclApb,
    PtcApb,
    SysctrlApb,
}
