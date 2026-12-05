//! Opt-in, append-only journal. No file IO, allocation or waiting in detours.
use std::{
    cell::UnsafeCell,
    sync::atomic::{AtomicU32, Ordering},
};
pub const CAPACITY: usize = 2 * 1024 * 1024;
#[repr(C)]
pub struct Journal {
    pub enabled: AtomicU32,
    pub used: AtomicU32,
    pub dropped: AtomicU32,
    lock: AtomicU32,
    bytes: UnsafeCell<[u8; CAPACITY]>,
}
// A single non-blocking writer owns the buffer; committed bytes are immutable.
unsafe impl Sync for Journal {}
impl Default for Journal {
    fn default() -> Self {
        Self::new()
    }
}
impl Journal {
    pub const fn new() -> Self {
        Self {
            enabled: AtomicU32::new(0),
            used: AtomicU32::new(0),
            dropped: AtomicU32::new(0),
            lock: AtomicU32::new(0),
            bytes: UnsafeCell::new([0; CAPACITY]),
        }
    }
    pub fn record(&self, direction: u32, tick: u32, socket: u32, bytes: &[u8]) {
        if self.enabled.load(Ordering::Relaxed) != 1 {
            return;
        }
        if self
            .lock
            .compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let used = self.used.load(Ordering::Relaxed) as usize;
        if bytes.len() > CAPACITY.saturating_sub(used).saturating_sub(16)
            || used.saturating_add(16) > CAPACITY
        {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        } else {
            let header = [direction, tick, socket, bytes.len() as u32];
            // Only the writer holding lock accesses uncommitted bytes.
            unsafe {
                let target = (*self.bytes.get()).as_mut_ptr().add(used);
                for (i, word) in header.iter().enumerate() {
                    std::ptr::copy_nonoverlapping(
                        word.to_le_bytes().as_ptr(),
                        target.add(i * 4),
                        4,
                    );
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), target.add(16), bytes.len());
            }
            self.used
                .store((used + 16 + bytes.len()) as u32, Ordering::Release);
        }
        self.lock.store(0, Ordering::Release);
    }
}
#[no_mangle]
pub static LabWire: Journal = Journal::new();

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_append_only_and_overflow_is_explicit() {
        // Heap allocation avoids the old guest/test thread's small stack.
        let journal = &LabWire;
        journal.record(1, 2, 3, b"excluded");
        assert_eq!(journal.used.load(Ordering::Acquire), 0);
        journal.enabled.store(1, Ordering::Relaxed);
        journal.record(2, 7, 8, b"abc");
        assert_eq!(journal.used.load(Ordering::Acquire), 19);
        unsafe {
            assert_eq!(
                &(*journal.bytes.get())[..19],
                &[2, 0, 0, 0, 7, 0, 0, 0, 8, 0, 0, 0, 3, 0, 0, 0, b'a', b'b', b'c']
            );
        }
        journal.lock.store(1, Ordering::Relaxed);
        journal.record(1, 8, 8, b"busy");
        journal.lock.store(0, Ordering::Relaxed);
        journal.record(1, 9, 8, &vec![0; CAPACITY]);
        assert_eq!(journal.used.load(Ordering::Acquire), 19);
        assert_eq!(journal.dropped.load(Ordering::Relaxed), 2);
        journal.used.store(u32::MAX, Ordering::Relaxed);
        journal.record(3, 10, 8, &[]);
        assert_eq!(journal.dropped.load(Ordering::Relaxed), 3);
    }
}
