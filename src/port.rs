#[repr(C)]
struct PORTRegisterBlock {
    groups: [PORTGroupRegisterBlock; 2],
}

#[repr(C, align(0x80))]
struct PORTGroupRegisterBlock {
    dir: u32,
    dirclr: u32,
    dirset: u32,
    dirtgl: u32,
    out: u32,
    outclr: u32,
    outset: u32,
    outtgl: u32,
    r#in: u32,
    ctrl: u32,
    wrconfig: u32,
    evctrl: u32,
    pmux: [u8; 16],
    pincfg: [u8; 32],
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum PortDirection {
    Input,
    Output,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum PortGroup {
    A = 0,
    B = 1,
}

#[derive(Clone, Copy)]
pub struct PortPin {
    group: PortGroup,
    number: u8,
}
impl PortPin {
    pub const PB02: Self = Self {
        group: PortGroup::B,
        number: 2,
    };
    // etc...
}

/// Interface for the PORT Peripheral.
#[allow(clippy::upper_case_acronyms)]
pub struct PORT(());
impl PORT {
    /// Create a new `PORT`.
    ///
    /// # Safety
    ///
    /// This method should only be called if no other instance of `PORT` exists.
    pub unsafe fn steal() -> Self {
        Self(())
    }

    /// SAFETY: The return pointer points to MMIO, therefore the pointer (and
    /// any derivative) can never be cast to a reference, and only volatile
    /// reads and writes are allowed on it.
    const fn ptr(&mut self) -> *mut PORTRegisterBlock {
        0x41000000 as *mut PORTRegisterBlock
    }

    /// Return Group of index N of PORT control registers.
    pub fn group(&mut self, group: PortGroup) -> PORTGroup<'_> {
        PORTGroup {
            group: unsafe { &raw mut (*self.ptr()).groups[group as usize] },
            _port: self,
        }
    }

    pub fn set_pin_direction(
        &mut self,
        pin: PortPin,
        direction: PortDirection,
    ) {
        self.group(pin.group)
            .set_pins_direction(1u32 << pin.number as u32, direction);
    }

    pub fn set_pin_output(&mut self, pin: PortPin, level: bool) {
        self.group(pin.group)
            .set_pins_output(1u32 << pin.number as u32, level);
    }
}

pub struct PORTGroup<'a> {
    group: *mut PORTGroupRegisterBlock,
    _port: &'a mut PORT,
}
impl PORTGroup<'_> {
    pub fn write_dir(&mut self, value: u32) {
        unsafe {
            let dir = &raw mut (*self.group).dir;
            dir.write_volatile(value);
        };
    }

    pub fn read_dir(&mut self) -> u32 {
        unsafe {
            let dir = &raw mut (*self.group).dir;
            dir.read_volatile()
        }
    }

    pub fn write_out(&mut self, value: u32) {
        unsafe {
            let out = &raw mut (*self.group).out;
            out.write_volatile(value);
        }
    }

    pub fn read_out(&mut self) -> u32 {
        unsafe {
            let out = &raw mut (*self.group).out;
            out.read_volatile()
        }
    }

    pub fn set_pins_direction(&mut self, mask: u32, direction: PortDirection) {
        let mut value = self.read_dir();
        match direction {
            PortDirection::Input => value &= !mask,
            PortDirection::Output => value |= mask,
        }
        self.write_dir(value);
    }

    pub fn set_pins_output(&mut self, mask: u32, level: bool) {
        let mut value = self.read_out();
        match level {
            false => value &= !mask,
            true => value |= mask,
        }
        self.write_out(value);
    }
}
