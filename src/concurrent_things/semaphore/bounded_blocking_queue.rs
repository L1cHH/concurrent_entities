use std::cell::UnsafeCell;
use std::collections::VecDeque;
use crate::concurrent_things::semaphore::semaphore::TaggedSemaphore;

pub struct Access {}

pub struct BoundedBlockingQueue<T, Tag> {
    buffer: UnsafeCell<VecDeque<T>>,
    mutex: TaggedSemaphore<Access>,
    full: TaggedSemaphore<Tag>,
    empty: TaggedSemaphore<Tag>
}

impl <T, Tag> BoundedBlockingQueue<T, Tag> {
    pub fn new(capacity: usize) -> Self {
        BoundedBlockingQueue {
            buffer: UnsafeCell::new(VecDeque::with_capacity(capacity)),
            mutex: TaggedSemaphore::new(1),
            empty: TaggedSemaphore::new(capacity as i32),
            full: TaggedSemaphore::new(0)
        }
    }

    pub fn put(&self, el: T) {
        let p = self.empty.acquire();
        {
            let access = self.mutex.acquire();
            unsafe { &mut *self.buffer.get() }.push_back(el);
        }
        self.full.move_permit(p);
    }

    pub fn take(&self) -> T {
        let p = self.full.acquire();
        let el = {
            let access = self.mutex.acquire();
            unsafe { &mut *self.buffer.get() }.pop_front().unwrap()
        };
        self.empty.move_permit(p);
        el
    }
}

unsafe impl <T, Tag> Send for BoundedBlockingQueue<T, Tag> {}
unsafe impl <T, Tag> Sync for BoundedBlockingQueue<T, Tag> {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    // Простая метка для семафоров
    #[derive(Debug)]
    struct Tag;

    #[test]
    fn single_thread_put_take() {
        let queue = BoundedBlockingQueue::<i32, Tag>::new(2);

        queue.put(10);
        queue.put(20);

        let x = queue.take();
        let y = queue.take();

        assert_eq!(x, 10);
        assert_eq!(y, 20);
    }

    #[test]
    fn put_take_interleaved() {
        let queue = BoundedBlockingQueue::<i32, Tag>::new(1);

        queue.put(1);
        let x = queue.take();
        assert_eq!(x, 1);

        queue.put(2);
        let y = queue.take();
        assert_eq!(y, 2);
    }

    #[test]
    fn multi_thread_producer_consumer() {
        let queue = Arc::new(BoundedBlockingQueue::<i32, Tag>::new(3));
        let q1 = queue.clone();
        let q2 = queue.clone();

        // Producer
        let producer = thread::spawn(move || {
            for i in 0..10 {
                q1.put(i);
                thread::sleep(Duration::from_millis(10));
            }
        });

        // Consumer
        let consumer = thread::spawn(move || {
            let mut result = Vec::new();
            for _ in 0..10 {
                let v = q2.take();
                result.push(v);
            }
            result
        });

        producer.join().unwrap();
        let result = consumer.join().unwrap();

        assert_eq!(result, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn multi_thread_multiple_consumers() {
        let queue = Arc::new(BoundedBlockingQueue::<i32, Tag>::new(5));

        // Producer
        let producer = {
            let q = queue.clone();
            thread::spawn(move || {
                for i in 0..20 {
                    q.put(i);
                }
            })
        };

        // Two consumers
        let consumers: Vec<_> = (0..2)
            .map(|_| {
                let q = queue.clone();
                thread::spawn(move || {
                    let mut items = Vec::new();
                    for _ in 0..10 {
                        items.push(q.take());
                    }
                    items
                })
            })
            .collect();

        producer.join().unwrap();

        let mut all_results: Vec<_> = consumers
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect();

        all_results.sort();
        assert_eq!(all_results, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn bounded_capacity_blocks_correctly() {
        let queue = Arc::new(BoundedBlockingQueue::<i32, Tag>::new(2));
        let q1 = queue.clone();
        let q2 = queue.clone();

        // Producer fills queue
        let producer = thread::spawn(move || {
            q1.put(1);
            q1.put(2);
            // этот put должен подождать пока consumer что-то извлечет
            q1.put(3);
        });

        // Consumer с задержкой, чтобы producer успел заблокироваться
        let consumer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            let a = q2.take();
            let b = q2.take();
            let c = q2.take();
            vec![a, b, c]
        });

        producer.join().unwrap();
        let res = consumer.join().unwrap();

        assert_eq!(res, vec![1, 2, 3]);
    }
}