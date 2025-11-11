mod concurrent_things;

use crate::concurrent_things::atomics::atomic;

fn main() {
    let value = atomic::AtomicI64::new();
}



