use core::{arch::asm, cell::UnsafeCell};

/// A mutual exclusion type, that only allows getting access to its internal
/// value within a critical section.
pub struct Mutex<T> {
    // It is unsound to get a `&mut T` from a `&Wrapper<T>` unless we use the
    // special `UnsafeCell` type.
    inner: UnsafeCell<T>,
}

// `Sync` indicates that a type can be accessed concurrently from multiple
// execution contexts, and `Send` means that a type can be sent from one
// execution context to another. `Mutex` is only `Sync` when holding a type that
// is `Send`. Rust requires the types of globals to be `Sync`.
unsafe impl<T: Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    pub const fn new(value: T) -> Self {
        Self {
            inner: UnsafeCell::new(value),
        }
    }
    pub fn access<'t>(&'t self, token: &'t mut CriticalSection) -> &'t mut T {
        let _ = token;
        // SAFETY: We have exclusive access to `token`
        unsafe { &mut *self.inner.get() }
    }
}

/// A token type that proves the code is running within a critical section.
pub struct CriticalSection(());

/// Runs the closure `f` in a critical section. This runs `f` with an elevated
/// priority of 0, preventing concurrency with other execution contexts.
///
/// # Panics
///
/// Panics if called within an NMI (priority -2) or a HardFault (priority -1)
/// exception handler, or if interrupts are already disabled (for example, when
/// called recursively).
pub fn critical_section<T>(f: impl FnOnce(&mut CriticalSection) -> T) -> T {
    if is_negative_priority() {
        panic!("critical_section cannot be called within NMI or HardFault");
    }

    if is_interrupts_disabled() {
        panic!("critical_section cannot be called recursively");
    }

    disable_interrupts();

    let mut token = CriticalSection(());
    let value = f(&mut token);

    enable_interrupts();

    value
}

/// Returns true if currently executing the NMI (priority -2) or HardFault
/// (priority -1) handler.
fn is_negative_priority() -> bool {
    let ret: u32;
    unsafe { asm!("mrs {}, IPSR", out(reg) ret) }
    let exception_number = ret & 0x3F;

    const NMI: u32 = 2;
    const HARD_FAULT: u32 = 3;
    matches!(exception_number, NMI | HARD_FAULT)
}

fn is_interrupts_disabled() -> bool {
    let ret: u32;
    unsafe { asm!("mrs {}, PRIMASK", out(reg) ret) }
    (ret & 0b1) != 0
}

fn disable_interrupts() {
    // Change Processor State: Interrupt Disable (PRIMASK=1)
    unsafe { asm!("cpsid i") }
}

fn enable_interrupts() {
    // Change Processor State: Interrupt Enable (PRIMASK=0)
    unsafe { asm!("cpsie i") }
}
