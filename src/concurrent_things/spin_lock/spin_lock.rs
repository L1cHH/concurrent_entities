use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};

const WOULD_BLOCK_ERR: &str = "the lock have been already locked...";

pub struct SpinLock<T: ?Sized> {
    locked: AtomicBool,
    data: UnsafeCell<T>
}

impl <T: Sized> SpinLock<T> {
    pub fn new(data: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data)
        }
    }
}

impl <T: ?Sized> SpinLock<T> {

    pub fn lock(&self) -> SpinLockGuard<'_, T> {

        while self.locked.swap(true, Ordering::Acquire) { loop {std::hint::spin_loop()} }

        SpinLockGuard {
            lock: &self,
        }
    }

    pub fn try_lock(&self) -> Result<SpinLockGuard<'_, T>, &'static str> {
        if self.locked.swap(true, Ordering::Acquire) {
            return Err(WOULD_BLOCK_ERR)
        } else {
            Ok(
                SpinLockGuard {
                    lock: &self
                }
            )
        }
    }

    pub fn unlock(&self) {
        self.locked.store(false, Ordering::Release)
    }
}

unsafe impl <T: ?Sized + Send> Sync for SpinLock<T> {}
unsafe impl <T: ?Sized + Send> Send for SpinLock<T> {}


pub struct SpinLockGuard<'a, T: ?Sized + 'a> {
    lock: &'a SpinLock<T>,
}

impl <'a, T: ?Sized + 'a> Deref for SpinLockGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.lock.data.get() }
    }
}

impl <'a, T: ?Sized + 'a> DerefMut for SpinLockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.lock.data.get() }
    }
}

impl <'a, T: ?Sized + 'a> Drop for SpinLockGuard<'a, T> {
    fn drop(&mut self) {
        self.lock.unlock()
    }
}



