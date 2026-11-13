/// Interface for the PORT Peripheral.
#[allow(clippy::upper_case_acronyms)]
pub struct PORT(());
impl PORT {
    /// Create a new `PORT`.
    ///
    /// # Safety
    ///
    /// This method should only be called if no other instance of `PORT`
    /// exists.
    pub unsafe fn steal() -> Self {
        Self(())
    }
}
