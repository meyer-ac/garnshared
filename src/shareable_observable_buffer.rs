use crate::ck;
use crate::error_types::DetailedError;
use crate::linux::traits::ShmCompatible;
use crate::observable_event::ObservableEvent;
use hashed_type_def::{HashedTypeDef, start_hash_fnv1a};
use std::cell::UnsafeCell;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::hint::cold_path;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::pin::Pin;
use std::rc::Rc;

impl HashedTypeDef for ck::ck_ring_t {
    const TYPE_HASH_NATIVE: u128 = start_hash_fnv1a(b"ck::ck_ring_t");
}

#[derive(Debug)]
pub enum ShareableObservableBufferError {
    SizeIsZero,
    IncompatibleSize {
        size: usize,
        observable_event_size: usize,
    },
    CacheLinePairSizeIsZero,
    MisalignedCacheLinePairsRing {
        cache_line_pair_size: usize,
        ring_alignment: usize,
    },
    MisalignedCacheLinePairsUsize {
        cache_line_pair_size: usize,
        observable_event_alignment: usize,
    },
    DestinationMisaligned {
        cache_line_pair_size: usize,
        dest_addr: usize,
    },
    RingBufferFull,
}

impl Display for ShareableObservableBufferError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SizeIsZero => {
                write!(f, "SIZE must not be zero")
            }
            Self::IncompatibleSize {
                size,
                observable_event_size,
            } => {
                write!(
                    f,
                    "SIZE ({size}) must be a multiple of size_of::<ObservableEvent>() ({observable_event_size}) and SIZE / size_of::<ObservableEvent>() must be a power of 2 in [4, u32::MAX]."
                )
            }
            Self::CacheLinePairSizeIsZero => {
                write!(f, "CACHE_LINE_PAIR_SIZE must not be zero.")
            }
            Self::MisalignedCacheLinePairsRing {
                cache_line_pair_size,
                ring_alignment,
            } => {
                write!(
                    f,
                    "CACHE_LINE_PAIR_SIZE ({cache_line_pair_size}) must be a multiple of align_of::<UnsafeCell<ck::ck_ring_t>>() ({ring_alignment})."
                )
            }
            Self::MisalignedCacheLinePairsUsize {
                cache_line_pair_size,
                observable_event_alignment,
            } => {
                write!(
                    f,
                    "CACHE_LINE_PAIR_SIZE ({cache_line_pair_size}) must be a multiple of align_of::<ObservableEvent>() ({observable_event_alignment})."
                )
            }
            Self::DestinationMisaligned {
                cache_line_pair_size,
                dest_addr,
            } => {
                write!(
                    f,
                    "Destination ({dest_addr:x}) must be aligned to CACHE_LINE_PAIR_SIZE ({cache_line_pair_size})."
                )
            }
            Self::RingBufferFull => {
                write!(f, "The ring buffer is full.")
            }
        }
    }
}

impl Error for ShareableObservableBufferError {}

/// # Notes
/// - `SIZE` must be non-zero
/// - `SIZE` must be a multiple of `size_of::<ObservableEvent>()`
/// - `SIZE / size_of::<ObservableEvent>()` must not be greater than `u32::MAX`
/// - `SIZE / size_of::<ObservableEvent>()` must be at least 4
/// - `SIZE / size_of::<ObservableEvent>()` must be a power of 2
/// - `CACHE_LINE_PAIR_SIZE` must be non-zero
/// - `CACHE_LINE_PAIR_SIZE` must be a multiple of `align_of::<UnsafeCell<ck::ck_ring_t>>()`
/// - `CACHE_LINE_PAIR_SIZE` must be a multiple of `align_of::<ObservableEvent>()`
#[repr(C)]
#[derive(HashedTypeDef)]
pub struct ShareableObservableBuffer<const SIZE: usize, const CACHE_LINE_PAIR_SIZE: usize> {
    ring: UnsafeCell<ck::ck_ring_t>,
    mem0: UnsafeCell<[u8; CACHE_LINE_PAIR_SIZE]>,
    mem1: UnsafeCell<[u8; SIZE]>,
    _marker: PhantomData<Rc<()>>,
}

impl<const SIZE: usize, const CACHE_LINE_PAIR_SIZE: usize>
    ShareableObservableBuffer<SIZE, CACHE_LINE_PAIR_SIZE>
{
    /// # Notes
    /// - `dest` must be aligned to `CACHE_LINE_PAIR_SIZE`
    /// - on `Err`, the caller must treat dest as uninitialized.
    pub fn init(dest: Pin<&mut MaybeUninit<Self>>) -> Result<&Self, DetailedError> {
        if SIZE == 0 {
            return Err(DetailedError::add_metadata(
                ShareableObservableBufferError::SizeIsZero,
            ));
        }

        if !SIZE.is_multiple_of(size_of::<ObservableEvent>())
            || SIZE / size_of::<ObservableEvent>() > u32::MAX as usize
            || SIZE / size_of::<ObservableEvent>() < 4
            || !(SIZE / size_of::<ObservableEvent>()).is_power_of_two()
        {
            return Err(DetailedError::add_metadata(
                ShareableObservableBufferError::IncompatibleSize {
                    size: SIZE,
                    observable_event_size: size_of::<ObservableEvent>(),
                },
            ));
        }

        if CACHE_LINE_PAIR_SIZE == 0 {
            return Err(DetailedError::add_metadata(
                ShareableObservableBufferError::CacheLinePairSizeIsZero,
            ));
        }

        if !CACHE_LINE_PAIR_SIZE.is_multiple_of(align_of::<ck::ck_ring_t>()) {
            return Err(DetailedError::add_metadata(
                ShareableObservableBufferError::MisalignedCacheLinePairsRing {
                    cache_line_pair_size: CACHE_LINE_PAIR_SIZE,
                    ring_alignment: align_of::<ck::ck_ring_t>(),
                },
            ));
        }

        if !CACHE_LINE_PAIR_SIZE.is_multiple_of(align_of::<ObservableEvent>()) {
            return Err(DetailedError::add_metadata(
                ShareableObservableBufferError::MisalignedCacheLinePairsUsize {
                    cache_line_pair_size: CACHE_LINE_PAIR_SIZE,
                    observable_event_alignment: align_of::<ObservableEvent>(),
                },
            ));
        }

        if !dest.as_ptr().addr().is_multiple_of(CACHE_LINE_PAIR_SIZE) {
            return Err(DetailedError::add_metadata(
                ShareableObservableBufferError::DestinationMisaligned {
                    cache_line_pair_size: CACHE_LINE_PAIR_SIZE,
                    dest_addr: dest.as_ptr().addr(),
                },
            ));
        }

        // SAFETY: The pinned value won't move as it isn't moved inside this function and the
        // pointer is discarded upon returning
        let dest = unsafe { dest.get_unchecked_mut() }
            .as_mut_ptr()
            .cast::<Self>();

        // SAFETY: It is safe to write to the ring. Pointer is large enough and aligned.
        //    dest aligns with the ring field in the struct.
        unsafe {
            #[allow(clippy::cast_possible_truncation)] // We checked this
            ck::ck_ring_init(dest.cast(), (SIZE / size_of::<ObservableEvent>()) as u32);
        }

        // SAFETY: Initialization can't fail
        Ok(unsafe { dest.as_ref_unchecked() })
    }

    fn ptr_to_buffer(&self) -> &UnsafeCell<[u8; SIZE]> {
        let mut buffer = (&raw const self.mem0).cast::<u8>();
        if !buffer.addr().is_multiple_of(CACHE_LINE_PAIR_SIZE) {
            // SAFETY: Address can't wrap because the upper half of
            //   the address space is reserved to the Linux kernel. The constructors guarantee that the
            //   buffer is large enough
            unsafe {
                buffer = buffer.add(CACHE_LINE_PAIR_SIZE - (buffer.addr() % CACHE_LINE_PAIR_SIZE));
            }
        }

        // SAFETY: all bit patterns are valid, no mutable references exist (no interface for that)
        unsafe { buffer.cast::<UnsafeCell<[u8; SIZE]>>().as_ref_unchecked() }
    }

    /// # Safety
    /// Only one thread of one process may ever call this method
    #[allow(clippy::inline_always)]
    #[inline(always)]
    pub unsafe fn enqueue(
        &self,
        mut value: ObservableEvent,
    ) -> Result<(), ShareableObservableBufferError> {
        if unsafe {
            ck::ck_ring_enqueue_spsc_garn(
                self.ring.get(),
                self.ptr_to_buffer().get().cast(),
                &raw mut value,
            )
        } {
            Ok(())
        } else {
            cold_path();
            Err(ShareableObservableBufferError::RingBufferFull)
        }
    }

    /// # Safety
    /// Only one thread of one process may ever call this method
    #[inline]
    pub unsafe fn dequeue(&self) -> Option<ObservableEvent> {
        let mut value = MaybeUninit::<ObservableEvent>::uninit();
        if unsafe {
            ck::ck_ring_dequeue_spsc_garn(
                self.ring.get(),
                self.ptr_to_buffer().get().cast(),
                value.as_mut_ptr().cast(),
            )
        } {
            Some(unsafe { value.assume_init() })
        } else {
            None
        }
    }
}

unsafe impl<const SIZE: usize, const CACHE_LINE_PAIR_SIZE: usize> Sync
    for ShareableObservableBuffer<SIZE, CACHE_LINE_PAIR_SIZE>
{
}

unsafe impl<const SIZE: usize, const CACHE_LINE_PAIR_SIZE: usize> ShmCompatible
    for ShareableObservableBuffer<SIZE, CACHE_LINE_PAIR_SIZE>
{
}
