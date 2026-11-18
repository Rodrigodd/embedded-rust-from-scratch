pub struct EIC(());
impl EIC {
    /// Create a new `EIC`.
    ///
    /// # Safety
    ///
    /// This method should only be called if no other instance of `EIC`
    /// exists.
    pub unsafe fn steal() -> Self {
        Self(())
    }

    /// SAFETY: The return pointer points to MMIO, therefore the pointer (and
    /// any derivative) can never be cast to a reference, and only volatile
    /// reads and writes are allowed on it.
    fn ptr(&mut self) -> *mut EICRegisterBlock {
        0x40002800 as *mut EICRegisterBlock
    }

    pub fn enable(&mut self, enable: bool) {
        unsafe {
            let ctrla = &raw mut (*self.ptr()).ctrla;
            let syncbusy = &raw mut (*self.ptr()).syncbusy;

            // Enable or disable the EIC
            ctrla.write_volatile((enable as u8) << 1);
            // wait for SYNCBUSY.ENABLE, so enable-protected registers (like
            // CONFIG) are only written after the EIC is actually disabled.
            while (syncbusy.read_volatile() & (1u32 << 1)) != 0 {}
        }
    }

    pub fn set_extint_config(
        &mut self,
        extint: u8,
        filter: bool,
        sense: EicSensing,
    ) {
        unsafe {
            let config0 = &raw mut (*self.ptr()).config0;

            // configure pin-sensing.
            let idx = extint as usize / 8;
            let offset = (extint % 8) * 4;
            let reg = config0.add(idx);
            let value = reg.read_volatile();
            let v = ((filter as u32) << 3) | (sense as u32);

            reg.write_volatile((value & !(0x0F << offset)) | (v << offset));
        }
    }

    pub fn get_extint_config(&mut self, extint: u8) -> (bool, EicSensing) {
        unsafe {
            let config0 = &raw mut (*self.ptr()).config0;

            // read pin-sensing configuration.
            let idx = extint as usize / 8;
            let offset = (extint % 8) * 4;
            let reg = config0.add(idx);
            let value = reg.read_volatile() >> offset;
            (
                value & (1 << 3) != 0,
                EicSensing::try_from((value & 0b111) as u8)
                    .unwrap_or(EicSensing::None),
            )
        }
    }

    /// Enables or disables the interrupt for EXTINTn, where n is `extint`.
    pub fn enable_interrupt(&mut self, extint: u8, enable: bool) {
        unsafe {
            if enable {
                let reg = &raw mut (*self.ptr()).intenset;
                reg.write_volatile(1u32 << extint);
            } else {
                let reg = &raw mut (*self.ptr()).intenclr;
                reg.write_volatile(1u32 << extint);
            }
        }
    }

    /// Clears the interrupt flag for EXTINTn, where n is `extint`.
    pub fn clear_interrupt(&mut self, extint: u8) {
        unsafe {
            let reg = &raw mut (*self.ptr()).intflag;
            reg.write_volatile(1u32 << extint);
        }
    }
}

#[repr(C)]
struct EICRegisterBlock {
    ctrla: u8,
    nmictr: u8,
    nmiflag: u16,
    syncbusy: u32,
    evctrl: u32,
    intenclr: u32,
    intenset: u32,
    intflag: u32,
    asynch: u32,
    config0: u32,
    config1: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EicSensing {
    None = 0,
    Rise = 1,
    Fall = 2,
    Both = 3,
    High = 4,
    Low = 5,
    // Reserved = 6-7,
}
impl TryFrom<u8> for EicSensing {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => Self::None,
            1 => Self::Rise,
            2 => Self::Fall,
            3 => Self::Both,
            4 => Self::High,
            5 => Self::Low,
            _ => return Err(()),
        })
    }
}
