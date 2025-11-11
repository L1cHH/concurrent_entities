use std::hint::spin_loop;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::atomic::Ordering::{Acquire, Release};

pub struct TicketLock {
    owner_ticket: AtomicI64,
    next_free_ticket: AtomicI64
}

impl TicketLock {

    pub fn new() -> Self {
        TicketLock {
            owner_ticket: AtomicI64::new(0),
            next_free_ticket: AtomicI64::new(0)
        }
    }

    pub fn lock(&self) {
        let curr_ticket = self.next_free_ticket.fetch_add(1, Acquire);

        while curr_ticket != self.owner_ticket.load(Acquire) {
            spin_loop()
        }

    }

    pub fn try_lock(&self) -> bool {
        let curr_ticket = self.next_free_ticket.load(Acquire);
        let curr_owner = self.owner_ticket.load(Acquire);

        if curr_ticket != curr_owner { return false }

        if self.next_free_ticket.compare_exchange(curr_ticket, curr_ticket + 1, Acquire, Ordering::Relaxed) == Ok(curr_ticket) {
            true
        } else {
            false
        }
    }

    pub fn unlock(&self) {
        self.owner_ticket.fetch_add(1, Release);
    }
}



mod tests {
    use std::sync::Arc;
    use std::thread::yield_now;
    use std::time::Duration;
    use super::*;

    #[test]
    fn one_thread_try_lock() {
        let ticket_lock = TicketLock::new();
        assert_eq!(ticket_lock.try_lock(), true);
    }

    #[test]
    fn two_thread_try_lock() {
        let ticket_lock = Arc::new(TicketLock::new());

        let ticket_lock_c = ticket_lock.clone();
        let th1 = std::thread::spawn(move || {
            ticket_lock_c.try_lock()
        });



        let th2 = std::thread::spawn(move || {
            ticket_lock.try_lock()
        });

        let first = th1.join().unwrap();
        let second = th2.join().unwrap();

        assert_ne!((first, second), (true, true));
        assert_ne!((first, second), (false, false));
    }

    #[test]
    fn three_thread_lock() {
        let ticket_lock = Arc::new(TicketLock::new());

        let given_tickets = Arc::new(AtomicI64::new(0));

        let ticket_lock_c = ticket_lock.clone();
        let given_tickets_c = given_tickets.clone();
        std::thread::spawn(move || {
            given_tickets_c.fetch_add(1, Release);
            ticket_lock_c.lock();
        });

        let ticket_lock_c = ticket_lock.clone();
        let given_tickets_c = given_tickets.clone();
        std::thread::spawn(move || {
            given_tickets_c.fetch_add(1, Release);
            ticket_lock_c.lock();
        });

        let ticket_lock_c = ticket_lock.clone();
        let given_tickets_c = given_tickets.clone();
        std::thread::spawn(move || {
            given_tickets_c.fetch_add(1, Release);
            ticket_lock_c.lock();
        });

        while given_tickets.load(Acquire) != 3 {}

        std::thread::sleep(Duration::from_millis(200));

        assert_eq!(ticket_lock.owner_ticket.load(Acquire), 0);
        assert_eq!(ticket_lock.next_free_ticket.load(Acquire), 3);
    }
}