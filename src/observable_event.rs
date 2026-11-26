use num_enum::{IntoPrimitive, TryFromPrimitive};
use crate::resource_id::ResourceId;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObservableEvent {
    event_type_and_resource_id: u64,
    timestamp_nanos: u64,
}

impl ObservableEvent {
    #[allow(clippy::inline_always)]
    #[inline(always)]
    pub fn new<T>(event_type: T, resource_id: ResourceId, timestamp_nanos: u64) -> Self
        where T: Into<u8> {
        Self {
            event_type_and_resource_id: (u64::from(event_type.into()) << 56) | resource_id.as_u64(),
            timestamp_nanos,
        }
    }

    pub fn event_type<T>(&self) -> Result<T, T::Error>
        where T: TryFrom<u8> {
        T::try_from((self.event_type_and_resource_id >> 56) as u8)
    }

    #[allow(clippy::inline_always)]
    #[inline(always)]
    #[must_use]
    pub fn resource_id(&self) -> ResourceId {
        ResourceId::new(self.event_type_and_resource_id & 0x00FF_FFFF_FFFF_FFFF).unwrap()
    }

    #[must_use]
    pub fn timestamp_nanos(&self) -> u64 {
        self.timestamp_nanos
    }
}

#[derive(IntoPrimitive, TryFromPrimitive)]
#[repr(u8)]
pub enum MutexEvent {
    Lock = 0,
    LockSuccess = 1,
    LockFailure = 2,
    LockLenient = 3,
    LockLenientSuccess = 4,
    LockLenientFailure = 5,
    TryLock = 6,
    TryLockSuccess = 7,
    TryLockFailure = 8,
    TryLockLenient = 9,
    TryLockLenientSuccess = 10,
    TryLockLenientFailure = 11,
    Unlock = 12,
    UnlockSuccess = 13,
    UnlockFailure = 14,
}