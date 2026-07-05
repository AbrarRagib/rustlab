//! CHAPTER 08 — CLOSURES & ITERATORS
//! Run me: `cargo run --example 08_closures_iterators`
//!
//! Iterators are LAZY, chainable, and compile down to the same machine
//! code as hand-written loops. This is "zero-cost abstraction".

fn main() {
    // ---- Closures: anonymous functions that capture their environment ----
    let factor = 3;
    let triple = |x: i32| x * factor; // captures `factor` by reference
    println!("triple(7) = {}", triple(7));

    // Three closure traits (the compiler picks the least restrictive):
    //   Fn      — borrows immutably        (call many times)
    //   FnMut   — borrows mutably          (call many times, mutates)
    //   FnOnce  — takes ownership          (call at most once)
    let mut counter = 0;
    let mut incr = || { counter += 1; counter }; // FnMut
    incr(); incr();
    println!("counter = {}", incr());

    let owned = String::from("moved in");
    let consume = move || owned; // `move` forces ownership capture (FnOnce)
    println!("consumed: {}", consume());

    // ---- Iterator adapters (lazy) + consumers (eager) -----------------------
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let evens_squared: Vec<i32> = nums
        .iter()
        .filter(|&&x| x % 2 == 0) // adapter: keep evens
        .map(|&x| x * x)          // adapter: square them
        .collect();               // consumer: materialize a Vec
    println!("even squares = {evens_squared:?}");

    let total: i32 = nums.iter().sum();
    let max = nums.iter().max();
    let any_big = nums.iter().any(|&x| x > 8);
    println!("sum = {total}, max = {max:?}, any > 8? {any_big}");

    // enumerate, zip, take, skip, rev, chain — everyday tools:
    let letters = ["a", "b", "c"];
    for (i, l) in letters.iter().enumerate() { print!("{i}:{l} "); }
    println!();
    let pairs: Vec<(i32, &str)> = nums.iter().copied().zip(letters).collect();
    println!("zipped = {pairs:?}");
    let window: Vec<&i32> = nums.iter().skip(2).take(3).collect();
    println!("skip 2 take 3 = {window:?}");

    // fold: the universal reducer
    let product: i64 = (1..=10).fold(1i64, |acc, x| acc * x);
    println!("10! = {product}");

    // flat_map + chars: iterators nest beautifully
    let words = ["hello", "rust"];
    let all_chars: String = words.iter().flat_map(|w| w.chars()).collect();
    println!("flattened = {all_chars}");

    // iter() borrows, iter_mut() mutably borrows, into_iter() takes ownership
    let mut scores = vec![1, 2, 3];
    scores.iter_mut().for_each(|s| *s += 100);
    println!("boosted = {scores:?}");

    // ---- Build your OWN iterator: implement one method, get ~75 for free ---
    let fib: Vec<u64> = Fibonacci { curr: 0, next: 1 }.take(10).collect();
    println!("fibonacci = {fib:?}");
}

struct Fibonacci { curr: u64, next: u64 }

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.curr;
        self.curr = self.next;
        self.next = out + self.next;
        Some(out) // infinite iterator — callers use .take(n)
    }
}
