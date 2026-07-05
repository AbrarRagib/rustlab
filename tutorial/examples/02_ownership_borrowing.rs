//! CHAPTER 02 — OWNERSHIP & BORROWING (Rust's crown jewel)
//! Run me: `cargo run --example 02_ownership_borrowing`
//!
//! THE THREE RULES:
//!   1. Each value has exactly ONE owner.
//!   2. When the owner goes out of scope, the value is dropped (freed).
//!   3. You may have EITHER many immutable borrows (&T)
//!      OR exactly one mutable borrow (&mut T) — never both at once.

fn main() {
    // ---- Move semantics -------------------------------------------------
    let s1 = String::from("hello"); // heap-allocated
    let s2 = s1;                    // ownership MOVES to s2 (no deep copy)
    // println!("{s1}");            // ❌ compile error: s1 was moved!
    println!("s2 = {s2}");

    // Stack-only types implement `Copy`, so they are copied, not moved.
    let n1 = 5;
    let n2 = n1;
    println!("n1 = {n1}, n2 = {n2} — both fine, i32 is Copy");

    // clone() = explicit deep copy when you really need two owners.
    let a = String::from("data");
    let b = a.clone();
    println!("a = {a}, b = {b}");

    // ---- Functions take ownership too ------------------------------------
    let s = String::from("gift");
    take_ownership(s);
    // println!("{s}");  // ❌ s was moved into the function

    // ---- Borrowing: use without owning ------------------------------------
    let text = String::from("borrow me");
    let len = calculate_length(&text); // & = lend a reference
    println!("'{text}' is {len} chars — still usable, we only lent it!");

    // ---- Mutable borrows ----------------------------------------------------
    let mut msg = String::from("hello");
    add_world(&mut msg);
    println!("{msg}");

    // Only ONE &mut at a time — prevents data races AT COMPILE TIME:
    let r1 = &msg;
    let r2 = &msg;         // many immutable borrows: fine
    println!("{r1} {r2}");
    let r3 = &mut msg;     // OK: r1/r2 are no longer used after this point
    r3.push('!');          //     (this is called Non-Lexical Lifetimes)
    println!("{r3}");

    // ---- Slices: borrowed views into data ------------------------------------
    let sentence = String::from("hello brave world");
    let first = first_word(&sentence);
    println!("first word = {first}");
    let nums = [1, 2, 3, 4, 5];
    let mid: &[i32] = &nums[1..4]; // slice of an array
    println!("middle slice = {mid:?}");
}

fn take_ownership(s: String) {
    println!("I now own: {s}");
} // s dropped here — memory freed, no garbage collector needed

fn calculate_length(s: &String) -> usize {
    s.len()
} // s is just a reference; nothing is dropped

fn add_world(s: &mut String) {
    s.push_str(", world");
}

/// &str (string slice) is the idiomatic parameter type — accepts both
/// &String and string literals.
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
