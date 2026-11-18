#[repr(C)]
// See section 27.6 of PIC32CM6408PL10064 Data Sheet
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

#[derive(Clone, Copy)]
pub enum PortDirection {
    Input,
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PortGroup {
    A = 0,
    B = 1,
}

pub struct PortPinConfig {
    /// Enable peripheral multiplexer.
    pub peripheral_multiplexer: bool,
    /// Enable connection between the pin and the peripherals, including PORT
    /// itself.
    pub input_buffer_enable: bool,
    /// Enable pull-up resistor. Pulls with ~20kΩ. Requires `OUT=1` to work.
    pub pull_enable: bool,
    /// Enable output driver slew rate limit.
    pub slew_rate_limit: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PortPin {
    group: PortGroup,
    number: u8,
}
impl PortPin {
    pub const PB02: Self = groupb(2);
    pub const PB03: Self = groupb(3);
    // etc...

    /// Returns the number of the associated EXTINTn line, if any.
    ///
    /// See section 2.3. "Pinout and Multiplexing" of the datasheet.
    pub fn extint(&self) -> Option<u8> {
        Some(match *self {
            Self::PB02 => 2,
            Self::PB03 => 3,
            // etc...
            _ => return None,
        })
    }
}

const fn groupb(number: u8) -> PortPin {
    PortPin {
        group: PortGroup::B,
        number,
    }
}

/// Interface for the PORT Peripheral.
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

    pub fn set_pin_config(&mut self, pin: PortPin, config: PortPinConfig) {
        self.group(pin.group).set_pin_config(pin.number, config);
    }

    pub fn read_pin(&mut self, pin: PortPin) -> bool {
        self.group(pin.group).read_pin(pin.number)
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

    /// Set the peripheral function for the pin.
    ///
    /// See section 2.3. "Pinout and Multiplexing" of the datasheet for the
    /// functions avaliable for each pin, and they corresponding number (from A
    /// to J).
    pub fn set_pin_mux(&mut self, pin: PortPin, peripheral_function: u8) {
        self.group(pin.group)
            .set_pin_mux(pin.number, peripheral_function);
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

    fn set_pin_config(&mut self, number: u8, config: PortPinConfig) {
        unsafe {
            let reg = &raw mut (*self.group).pincfg[number as usize];
            let value = (config.slew_rate_limit as u8) << 4
                | (config.pull_enable as u8) << 2
                | (config.input_buffer_enable as u8) << 1
                | (config.peripheral_multiplexer as u8);
            reg.write_volatile(value);
        }
    }

    fn read_pin(&self, number: u8) -> bool {
        unsafe {
            let reg = &raw const (*self.group).r#in;
            reg.read_volatile() & (1 << number) != 0
        }
    }

    fn set_pin_mux(&self, number: u8, peripheral_function: u8) {
        unsafe {
            let idx = number / 2;
            let offset = 4 * (number % 2);
            let reg = &raw mut (*self.group).pmux[idx as usize];
            let value = reg.read_volatile();
            reg.write_volatile(
                (value & !(0xF << offset)) | (peripheral_function << offset),
            );
        }
    }
}
