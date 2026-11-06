use crate::resource_id::ResourceId;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObservableEvent {
    event_type_and_resource_id: u64,
    timestamp_nanos: u64,
}

impl ObservableEvent {
    pub fn new<T>(event_type: T, resource_id: ResourceId, timestamp_nanos: u64) -> Self
        where T: Into<u8> {
        Self {
            event_type_and_resource_id: ((event_type.into() as u64) << 56) | resource_id.as_u64(),
            timestamp_nanos,
        }
    }

    pub fn event_type<T>(&self) -> Result<T, T::Error>
        where T: TryFrom<u8> {
        T::try_from((self.event_type_and_resource_id >> 56) as u8)
    }

    pub fn resource_id(&self) -> ResourceId {
        ResourceId::new(self.event_type_and_resource_id & 0x00FF_FFFF_FFFF_FFFF).unwrap()
    }

    pub fn timestamp_nanos(&self) -> u64 {
        self.timestamp_nanos
    }
}