use hashed_type_def::HashedTypeDef;

#[repr(transparent)]
#[derive(Copy, Clone, HashedTypeDef)]
pub struct ResourceId(u64);

impl ResourceId {
    /// Returns `None` if the provided id exceeds 56 bits.
    #[must_use]
    pub fn new(id: u64) -> Option<Self> {
        if id & 0xFF00_0000_0000_0000 != 0 {
            None
        } else {
            Some(Self(id))
        }
    }

    #[allow(clippy::inline_always)]
    #[inline(always)]
    #[must_use]
    pub fn as_u64(&self) -> u64 {
        self.0
    }
}