use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use crate::concurrent_things::win_mutex::mutex::{MutexGuard, WakeByAddressAll, WakeByAddressSingle, WaitOnAddress, INFINITE, Mutex};



//This impl does not guarantee fairness
pub struct CondVar {
    state: AtomicI32,
}

impl CondVar {

    pub fn new() -> Self {
        CondVar {
            state: AtomicI32::new(0)
        }
    }

    pub fn wait<'a, T: ?Sized>(&self, lock: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
        let cur_state = self.state.load(Ordering::Relaxed);
        let raw_mutex = lock.to_raw_mutex();

        while self.state.load(Ordering::Relaxed) == cur_state {
            unsafe {WaitOnAddress(&self.state as *const _ as *mut c_void, &cur_state as *const _ as *mut c_void, size_of::<u32>(), INFINITE);}
        }

        MutexGuard::from_raw(raw_mutex)
    }

    pub fn notify_one(&self) {
        &self.state.fetch_add(1, Ordering::Relaxed);
        unsafe { WakeByAddressSingle(&self.state as *const _ as *mut c_void) }
    }

    pub fn notify_all(&self) {
        &self.state.fetch_add(1, Ordering::Relaxed);
        unsafe { WakeByAddressAll(&self.state as *const _ as *mut c_void) }
    }
}


mod tests {

    use super::*;
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_notify_one_wakes_one_thread() {
        let cond = Arc::new(CondVar::new());
        let mtx = Arc::new(Mutex::new(false));

        let mut handles = vec![];

        for _ in 0..3 {
            let cond = cond.clone();
            let mtx = mtx.clone();

            handles.push(thread::spawn(move || {
                let guard = mtx.lock();
                let _guard = cond.wait(guard);
                // Когда просыпаемся — выходим
            }));
        }

        // немного ждём, чтобы все заснули
        thread::sleep(Duration::from_millis(100));

        cond.notify_one();

        // ждём, чтобы хотя бы один проснулся
        thread::sleep(Duration::from_millis(100));

        // хотя бы один поток должен завершиться, но не все
        let finished = handles.iter().filter(|h| h.is_finished()).count();
        assert!(finished >= 1 && finished < 3);
    }

    #[test]
    fn test_notify_all_wakes_all_threads() {
        let cond = Arc::new(CondVar::new());
        let mtx = Arc::new(Mutex::new(false));

        let mut handles = vec![];

        for _ in 0..5 {
            let cond = cond.clone();
            let mtx = mtx.clone();

            handles.push(thread::spawn(move || {
                let guard = mtx.lock();
                let _guard = cond.wait(guard);
            }));
        }

        thread::sleep(Duration::from_millis(100));
        cond.notify_all();

        // ждём завершения всех
        for h in handles {
            h.join().unwrap();
        }
    }

    #[test]
    fn test_condvar_multiple_rounds() {
        let cond = Arc::new(CondVar::new());
        let mtx = Arc::new(Mutex::new(false));

        for _ in 0..3 {
            let cond_clone = cond.clone();
            let mtx_clone = mtx.clone();

            let handle = thread::spawn(move || {
                let guard = mtx_clone.lock();
                let _guard = cond_clone.wait(guard);
            });

            thread::sleep(Duration::from_millis(100));
            cond.notify_one();
            handle.join().unwrap();
        }
    }

    #[test]
    fn test_no_spurious_wakeups() {
        let cond = Arc::new(CondVar::new());
        let mtx = Arc::new(Mutex::new(false));

        let cond_c = cond.clone();
        let mtx_c = mtx.clone();

        let handle = thread::spawn(move || {
            let guard = mtx_c.lock();
            let _guard = cond_c.wait(guard);
        });

        // без уведомления поток не должен завершиться
        thread::sleep(Duration::from_millis(200));
        assert!(!handle.is_finished());

        // теперь уведомим
        cond.notify_one();
        handle.join().unwrap();
    }
}


struct WaitedThread {
    state: AtomicI32
}

pub struct FairCondVar {
    blocked_threads: Mutex<VecDeque<Arc<WaitedThread>>>,

}

impl FairCondVar {
    pub fn wait<'a, T: ?Sized + 'a>(&self, lock: MutexGuard<'a, T>) -> MutexGuard<'a, T>{
        let waited_thread = Arc::new(WaitedThread { state: AtomicI32::new(0) });
        let blocked_state = 0;
        self.blocked_threads.lock().push_back(waited_thread.clone());
        let mut raw_mutex = lock.to_raw_mutex();

        while waited_thread.state.load(Ordering::Acquire) == blocked_state {
            unsafe { WaitOnAddress(&waited_thread.state as *const _ as *mut c_void, &blocked_state as *const _ as *mut c_void, size_of::<u32>(), INFINITE); }
        }

        MutexGuard::from_raw(raw_mutex)
    }

    pub fn notify_one(&self) {
        let mut guard = self.blocked_threads.lock();
        if let Some(blocked_thread) = guard.pop_front() {
            blocked_thread.state.fetch_add(1, Ordering::Release);
            drop(guard);
            unsafe { WakeByAddressSingle(&blocked_thread.state as *const _ as *mut c_void) }
        }

    }

    pub fn notify_all(&self) {
        let mut guard = self.blocked_threads.lock();
        while let Some(blocked_thread) = guard.pop_front() {
            blocked_thread.state.fetch_add(1, Ordering::Release);
            unsafe { WakeByAddressSingle(&blocked_thread.state as *const _ as *mut c_void) }
        }
    }
}