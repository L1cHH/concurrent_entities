use std::sync::{Condvar, Mutex};

struct BarrierState {
    count: usize,
    wave: usize
}

impl BarrierState {
    fn init() -> Self {
        BarrierState {
            count: 0,
            wave: 0
        }
    }
}


pub struct CyclicBarrier {
    n: usize,
    mutex: Mutex<BarrierState>,
    all_has_finished: Condvar
}

impl CyclicBarrier {
    pub fn new(n: usize) -> Self {
        CyclicBarrier {
            n,
            mutex: Mutex::new(BarrierState::init()),
            all_has_finished: Condvar::new()
        }
    }

    pub fn arrive_and_wait(&self) {
        let mut guard = self.mutex.lock().unwrap();
        let curr_wave = guard.wave;
        guard.count += 1;


        if guard.count == self.n {
            guard.count = 0;
            guard.wave += 1;
            self.all_has_finished.notify_all();
            return
        } else {
            while guard.wave == curr_wave {
                guard = self.all_has_finished.wait(guard).unwrap();
            }
        }
    }
}

unsafe impl Send for CyclicBarrier{}
unsafe impl Sync for CyclicBarrier{}


mod tests {
    use std::sync::Arc;
    use std::thread;
    use super::*;

    #[test]
    fn barrier_parallel_increment() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let barrier = Arc::new(CyclicBarrier::new(5));
        let counter = Arc::new(AtomicUsize::new(0));
        let mut handles = vec![];

        for _ in 0..5 {
            let b = barrier.clone();
            let c = counter.clone();
            handles.push(thread::spawn(move || {
                for _ in 0..10 {
                    c.fetch_add(1, Ordering::SeqCst);
                    b.arrive_and_wait();
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(counter.load(Ordering::SeqCst), 50);
    }
}