use std::sync::atomic::{AtomicBool, Ordering};

pub fn once(flag: &AtomicBool, message: std::fmt::Arguments<'_>) {
    if !flag.swap(true, Ordering::Relaxed) {
        eprintln!("{message}");
    }
}
