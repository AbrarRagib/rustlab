//! CHAPTER 12 — UNSAFE RUST (advanced!)
//! Run me: `cargo run --example 12_unsafe`
//!
//! `unsafe` doesn't turn off the borrow checker — it unlocks 5 extra powers
//! and says "I, the programmer, uphold the safety rules the compiler can't
//! verify here." Real-world Rust uses tiny unsafe cores wrapped in safe APIs.
//!
//! The five powers:
//!   1. Dereference raw pointers
//!   2. Call unsafe functions
//!   3. Access/modify mutable statics
//!   4. Implement unsafe traits
//!   5. Access union fields

fn main() {
    // ---- 1. Raw pointers ----------------------------------------------------
    let mut num = 5;
    let r1 = &num as *const i32; // creating raw pointers is SAFE...
    let r2 = &mut num as *mut i32;
    unsafe {
        // ...dereferencing them is not (could be dangling/aliased/unaligned).
        println!("r1 = {}, r2 = {}", *r1, *r2);
        *r2 = 10;
    }
    println!("num is now {num}");

    // ---- 2. Unsafe functions & safe wrappers ----------------------------------
    unsafe fn dangerous() -> i32 { 42 }
    let x = unsafe { dangerous() };
    println!("dangerous() = {x}");

    // The REAL pattern: safe function, unsafe inside, invariants checked.
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (a, b) = split_at_mut(&mut v, 3); // two &mut into ONE slice — the
    a[0] = 100;                            // borrow checker alone can't
    b[0] = 200;                            // prove this is disjoint, we can.
    println!("split halves: {a:?} {b:?}");

    // ---- std's checked/unchecked pairs -------------------------------------------
    let arr = [10, 20, 30];
    let second = unsafe { *arr.get_unchecked(1) }; // no bounds check: fast, unsafe
    println!("get_unchecked(1) = {second}");

    // ---- 3. Mutable statics ----------------------------------------------------------
    static mut REQUEST_COUNT: u32 = 0;
    unsafe {
        REQUEST_COUNT += 1;
        println!("requests = {REQUEST_COUNT}"); // data race risk with threads!
    }
    // (Prefer AtomicU32 in real code — safe AND thread-safe.)
    use std::sync::atomic::{AtomicU32, Ordering};
    static SAFE_COUNT: AtomicU32 = AtomicU32::new(0);
    SAFE_COUNT.fetch_add(1, Ordering::Relaxed);
    println!("atomic count = {}", SAFE_COUNT.load(Ordering::Relaxed));
}

/// A safe public API hiding a small, justified unsafe core.
/// This is (essentially) how the standard library implements it.
fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len); // WE enforce the invariant the compiler can't see
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
