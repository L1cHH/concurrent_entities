use std::ops::Deref;
use crate::concurrent_things::memory_ordering::memory_ordering::MemoryOrdering;


unsafe extern "C" {
    fn AtomicRelaxedStore(prt: *mut i64, new_value: i64);

    fn AtomicReleaseStore(prt: *mut i64, new_value: i64);

    fn AtomicSeqCstStore(prt: *mut i64, new_value: i64);

    fn AtomicRelaxedLoad(ptr: *const i64) -> i64;

    fn AtomicAcquireLoad(ptr: *const i64) -> i64;

    fn AtomicSeqCstLoad(ptr: *const i64) -> i64;

    fn AtomicSeqCstExchange(ptr: *mut i64, new_value: i64) -> i64;
}

#[repr(C, align(4))]
pub struct AtomicI64 {
    value: i64
}

impl AtomicI64 {

    pub fn new() -> Self {
        AtomicI64 {
            value: 0
        }
    }

    pub fn load(&self, memory_ordering: MemoryOrdering) -> i64 {
        match memory_ordering {
            MemoryOrdering::Relaxed => unsafe { AtomicRelaxedLoad(&self.value as *const i64) }
            MemoryOrdering::Acquire => unsafe { AtomicAcquireLoad(&self.value) }
            MemoryOrdering::Release => panic!("release memory ordering is only acceptable on write operations"),
            MemoryOrdering::SeqCst => unsafe { AtomicSeqCstLoad(&self.value) }
        }
    }

    pub fn store(&self, new_value: i64, memory_ordering: MemoryOrdering) {
        match memory_ordering {
            MemoryOrdering::Relaxed => unsafe { AtomicRelaxedStore(&self.value as *const _ as *mut i64, new_value) }
            MemoryOrdering::Acquire => panic!("acquire memory ordering is only acceptable on read operations"),
            MemoryOrdering::Release => unsafe { AtomicReleaseStore(&self.value as *const _ as *mut i64, new_value) }
            MemoryOrdering::SeqCst => unsafe { AtomicSeqCstStore(&self.value as *const _ as *mut i64, new_value) }
        }
    }

    pub fn exchange(&self, new_value: i64, memory_ordering: MemoryOrdering) -> i64 {
        match memory_ordering {
            _ => unsafe { AtomicSeqCstExchange(&self.value as *const _ as *mut i64, new_value) }
        }

    }
}




mod tests {
    use super::*;

    #[test]
    fn test_store_atomic_i64_in_single_one_thread() {
        let atomic = AtomicI64::new();
        atomic.store(15, MemoryOrdering::Relaxed);
        assert_eq!(15, atomic.value);
    }

    #[test]
    fn test_exchange_atomic_i64_in_single_one_thread() {
        let atomic = AtomicI64::new();

        let old = atomic.exchange(20, MemoryOrdering::Relaxed);
        assert_eq!(old, 0);
    }

    #[test]
    fn test_load_atomic_i64_in_single_one_thread() {
        let atomic = AtomicI64::new();
        let read_v = atomic.load(MemoryOrdering::Relaxed);
        assert_eq!(read_v, 0);
    }
}