use core::sync::atomic::{
    AtomicBool,
    Ordering::{Acquire, Relaxed, Release},
};

/// Lock uses [`core::sync::atomic::AtomicBool`] to acquire/release the lock for concurrency safe usage.
pub struct Lock(AtomicBool);
impl Lock {
    /// Create a lock using [`core::sync::atomic::AtomicBool`] that protects execution of arbitraty function passed into the [`Lock::lock`].
    pub fn new() -> Self {
        Self(AtomicBool::new(false))
    }

    /// Lock protects execution of arbitraty function in sense of concurrency. It potentially blocks until lock becomes available and then acquires it. Lock in automatically released after termination of passed function.
    pub fn lock(&self, f: impl FnOnce()) {
        loop {
            let locked = self.0.compare_exchange(false, true, Acquire, Relaxed);

            if locked.is_ok() {
                f();
                let _ = self.0.compare_exchange(true, false, Release, Relaxed);
                return;
            }
        }
    }
}
