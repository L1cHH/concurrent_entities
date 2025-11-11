use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicI32, Ordering};

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn WaitOnAddress(
        Address: *mut c_void,
        CompareAddress: *mut c_void,
        AddressSize: usize,
        dwMilliseconds: u32
    ) -> bool;

    pub fn WakeByAddressSingle(Address: *mut c_void);

    pub fn WakeByAddressAll(Address: *mut c_void);
}

pub const INFINITE: u32 = u32::MAX;
const SPIN_LIMIT: u32 = 100;
const WOULD_BLOCK: &str = "it's locked now...";
#[derive(Debug)]
struct InnerWinMutex {
    //0 - unlocked
    //1 - locked
    state: AtomicI32
}
impl InnerWinMutex {
    fn lock(&self) {
        let locked_value = 1;
        loop {

            for _ in 0..SPIN_LIMIT {
                if self.state.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed) == Ok(0) {
                    return
                }

                std::hint::spin_loop()
            }


            while self.state.load(Ordering::Relaxed) == 1 {
                unsafe {
                    WaitOnAddress(&self.state as *const _ as *mut c_void, &locked_value as *const _ as *mut c_void, size_of::<u32>(), INFINITE);
                }
            }
        }
    }

    fn try_lock(&self) -> bool {
        if self.state.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed) == Ok(0) {
            true
        } else {
            false
        }
    }

    fn unlock(&self) {
        self.state.store(0, Ordering::Release);
        unsafe { WakeByAddressSingle(&self.state as *const _ as *mut c_void) }
    }

    fn unlock_much(&self) {
        self.state.store(0, Ordering::Release);
        unsafe { WakeByAddressAll(&self.state as *const _ as *mut c_void) }
    }
}

#[derive(Debug)]
pub struct Mutex<T: ?Sized> {
    inner_mut: InnerWinMutex,
    data: UnsafeCell<T>,
}

impl <T: Sized> Mutex<T> {
    pub fn new(data: T) -> Self {
        Mutex {
            inner_mut: InnerWinMutex { state: AtomicI32::new(0)},
            data: UnsafeCell::new(data)
        }
    }
}


impl <T: ?Sized> Mutex <T> {
    pub fn lock(&self) -> MutexGuard<'_, T>{
        self.inner_mut.lock();
        MutexGuard {
            mutex: &self
        }
    }

    pub fn try_lock(&self) -> Result<MutexGuard<'_, T>, &'static str> {
        if self.inner_mut.try_lock() {
            return Ok(MutexGuard { mutex: &self })
        }

        Err(WOULD_BLOCK)
    }

    pub fn unlock(&self) {
        self.inner_mut.unlock()
    }

    pub fn get(&self) -> &T {
        unsafe { &*self.data.get() }
    }
}

unsafe impl<T: Send> Sync for Mutex<T> {}
unsafe impl<T: Send> Send for Mutex<T> {}


pub struct RawMutex<'a, T: ?Sized + 'a> {
    raw: &'a Mutex<T>
}

#[derive(Debug)]
pub struct MutexGuard<'a, T: ?Sized + 'a> {
    mutex: &'a Mutex<T>
}

impl <'a, T: ?Sized + 'a> MutexGuard<'a, T> {
    pub fn to_raw_mutex(self) -> RawMutex<'a, T> {
        let raw = self.mutex;
        drop(self);
        RawMutex {raw}
    }

    pub fn from_raw(raw_mutex: RawMutex<'a, T>) -> MutexGuard<'a, T> {
        raw_mutex.raw.lock()
    }
}

impl <'a, T: ?Sized> Deref for MutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
       unsafe {&*self.mutex.data.get() }
    }
}

impl <'a, T: ?Sized> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.mutex.data.get() }
    }
}

impl <'a, T: ?Sized> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        self.mutex.unlock()
    }
}


mod tests {
    use std::sync::Arc;
    use std::thread;
    use super::*;

    #[test]
    fn test_basic_lock_unlock() {
        let m = Mutex::new(0);

        {
            let mut guard = m.lock();
            unsafe { *guard += 1 };
        }

        assert_eq!(*m.get(), 1);
    }

    #[test]
    fn test_two_threads_increment() {
        let m = Arc::new(Mutex::new(0));
        let mut handles = vec![];

        for _ in 0..2 {
            let m2 = m.clone();
            handles.push(thread::spawn(move || {
                for _ in 0..1000 {
                    let _g = m2.lock();
                    unsafe { *m2.data.get() += 1 };
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(*m.get(), 2000);
    }

    #[test]
    fn test_no_deadlock_with_contention() {
        let m = Arc::new(Mutex::new(0));
        let mut threads = vec![];

        for _ in 0..10 {
            let m2 = m.clone();
            threads.push(thread::spawn(move || {
                for _ in 0..100 {
                    let _g = m2.lock();
                    unsafe { *m2.data.get() += 1 };
                }
            }));
        }

        for t in threads {
            t.join().unwrap();
        }

        assert_eq!(*m.get(), 1000);
    }

    #[test]
    fn test_lock_unlock_multiple_times() {
        let m = Mutex::new(0);
        for i in 0..10 {
            {
                let _g = m.lock();
                unsafe { *m.data.get() = i };
            }
            assert_eq!(*m.get(), i);
        }
    }

    #[test]
    fn test_stress_lock_unlock() {
        let m = Arc::new(Mutex::new(0));
        let mut threads = vec![];

        for _ in 0..8 {
            let m2 = m.clone();
            threads.push(thread::spawn(move || {
                for _ in 0..1000 {
                    let _g = m2.lock();
                    unsafe { *m2.data.get() += 1 };
                }
            }));
        }

        for t in threads {
            t.join().unwrap();
        }

        assert_eq!(*m.get(), 8000);
    }
}