#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct ResourceId(u64);

impl ResourceId {
    /// Returns `None` if the provided id exceeds 56 bits.
    pub fn new(id: u64) -> Option<Self> {
        if id & 0xFF00_0000_0000_0000 != 0 {
            None
        } else {
            Some(Self(id))
        }
    }

    pub fn as_u64(&self) -> u64 {
        self.0
    }
}