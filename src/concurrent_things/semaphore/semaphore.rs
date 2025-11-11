use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::atomic::Ordering::SeqCst;
use std::sync::{Condvar, Mutex};

//Semaphore allows to generate permits from nowhere
//because of calling release() without previous acquire(),
//so use TaggedSemaphore instead.
pub struct Semaphore {
    permits: Mutex<i32>,
    has_released: Condvar
}


impl Semaphore {
    pub fn new(init_permits: i32) -> Self {
        if init_permits < 0 {
            panic!("init permits must be greater than 0");
        }

        Semaphore {
            permits: Mutex::new(init_permits),
            has_released: Condvar::new()
        }
    }

    pub fn acquire(&self) {
        let mut permits = self.permits.lock().unwrap();

        while *permits == 0 {
            permits = self.has_released.wait(permits).unwrap();
        }

        *permits -= 1
    }

    pub fn release(&self) {
        let mut permits = self.permits.lock().unwrap();
        *permits += 1;
        self.has_released.notify_one();
    }
}


pub struct TaggedSemaphore<Tag> {
    permits: Mutex<i32>,
    has_released: Condvar,
    _marker: PhantomData<Tag>
}


pub struct Permit<'a, Tag> {
    sem: &'a TaggedSemaphore<Tag>
}

impl <'a, Tag> Drop for Permit<'_, Tag> {
    fn drop(&mut self) {
        self.sem.release()
    }
}

impl <Tag> TaggedSemaphore<Tag> {
    pub fn new(init_permits: i32) -> Self {
        TaggedSemaphore {
            permits: Mutex::new(init_permits),
            has_released: Condvar::new(),
            _marker: PhantomData
        }
    }

    pub fn acquire(&self) -> Permit<'_, Tag> {
        let mut permits = self.permits.lock().unwrap();

        while *permits == 0 {
            permits = self.has_released.wait(permits).unwrap();
        }

        *permits -= 1;

        Permit {
            sem: &self
        }
    }

    fn release(&self) {
        let mut permits = self.permits.lock().unwrap();
        *permits += 1;
        self.has_released.notify_one();
    }

    pub fn move_permit_and_get<'a>(&'a self, mut outer_permit: Permit<'a, Tag>) -> Permit<'a, Tag> {
        outer_permit.sem = &self;
        outer_permit
    }

    pub fn move_permit<'a>(&'a self, mut outer_permit: Permit<'a, Tag>) {
        outer_permit.sem = &self;
    }
}









