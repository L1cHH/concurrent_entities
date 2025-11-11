use std::sync::{Condvar, Mutex};

pub struct WaitGroup {
    mutex: Mutex<State>,
    has_read_zero: Condvar
}

struct State {
    count: usize,
    cycle: usize
}


impl WaitGroup {
    pub fn new() -> Self {
        WaitGroup {
            mutex: Mutex::new(State { count: 0, cycle: 0}),
            has_read_zero: Condvar::new()
        }
    }

    pub fn add(&self, count: usize) {
        self.mutex.lock().unwrap().count += count;
    }

    pub fn done(&self) {
        let mut guard = self.mutex.lock().unwrap();
        assert!(guard.count > 0, "negative WaitGroup counter");
        guard.count -= 1;

        if guard.count == 0 {
            guard.cycle += 1;
            self.has_read_zero.notify_all();
        }
    }

    pub fn wait(&self) {
        let mut guard = self.mutex.lock().unwrap();
        let curr_cycle = guard.cycle;

        while guard.cycle == curr_cycle {
            guard = self.has_read_zero.wait(guard).unwrap();
        }
    }
}

unsafe impl Send for WaitGroup {}
unsafe impl Sync for WaitGroup {}


mod tests {
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;
    use super::*;

    #[test]
    fn simple_waitgroup() {
        let wg = Arc::new(WaitGroup::new());
        let mut handles = vec![];

        for _ in 0..5 {
            let wg_clone = wg.clone();
            wg_clone.add(1);
            handles.push(thread::spawn(move || {
                thread::sleep(Duration::from_millis(10));
                wg_clone.done();
            }));
        }

        wg.wait();

        // Проверим, что wait вернулся (если бы нет — тест завис бы)
        assert!(true);
    }

    #[test]
    fn concurrent_add_example() {
        let wg = Arc::new(WaitGroup::new());
        let wg_outer = wg.clone();

        wg.add(1);
        thread::spawn(move || {
            wg.add(1);
            let wg_inner = wg.clone();
            thread::spawn(move || {
                wg_inner.done();
            });
            wg.done();
        });

        wg_outer.wait();
        // Если дошли до сюда — значит и внутренняя, и внешняя задачи завершились
        assert!(true);
    }

    #[test]
    fn cyclic_example() {
        let wg = Arc::new(WaitGroup::new());
        let pool: Vec<_> = (0..8).map(|_| {
            let wg = wg.clone();
            thread::spawn(move || {
                for _ in 0..2 {
                    wg.add(1);
                    thread::sleep(Duration::from_millis(5));
                    wg.done();
                }
            })
        }).collect();

        wg.wait(); // Ждём, пока первая волна завершится

        // Используем WaitGroup снова
        wg.add(1);
        let wg2 = wg.clone();
        thread::spawn(move || {
            wg2.add(1);
            thread::sleep(Duration::from_millis(5));
            wg2.done();
            wg2.done();
        });

        wg.wait(); // Ждём вторую "волну"

        for h in pool {
            h.join().unwrap();
        }

        assert!(true);
    }

    #[test]
    fn multiple_waiters() {
        let wg = Arc::new(WaitGroup::new());
        let wg_shared = wg.clone();

        wg.add(2);

        let w1 = {
            let wg = wg_shared.clone();
            thread::spawn(move || {
                wg.wait();
            })
        };

        let w2 = {
            let wg = wg_shared.clone();
            thread::spawn(move || {
                wg.wait();
            })
        };

        // Завершаем "работу"
        let w3 = {
            let wg = wg_shared.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(20));
                wg.done();
                wg.done();
            })
        };

        w1.join().unwrap();
        w2.join().unwrap();
        w3.join().unwrap();
    }
}