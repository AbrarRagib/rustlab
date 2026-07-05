//! CHAPTER 01 — THE BASICS
//! Run me: `cargo run --example 01_basics`
//!
//! Covers: variables, mutability, shadowing, scalar & compound types,
//! functions, expressions vs statements, and control flow.

fn main() {
    // ---- Variables & mutability -------------------------------------
    let x = 5;            // immutable by default (a Rust superpower!)
    let mut y = 10;       // `mut` opts into mutability
    y += x;
    println!("x = {x}, y = {y}");

    // Shadowing: re-declare a name, even with a NEW type.
    let spaces = "   ";
    let spaces = spaces.len(); // &str -> usize. Totally legal.
    println!("spaces = {spaces}");

    // Constants: always typed, always immutable, SCREAMING_SNAKE_CASE.
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {MAX_POINTS}");

    // ---- Scalar types ------------------------------------------------
    let a: i32 = -42;         // signed ints: i8 i16 i32 i64 i128 isize
    let b: u64 = 42;          // unsigned:    u8 u16 u32 u64 u128 usize
    let pi: f64 = 3.14159;    // floats: f32, f64 (default)
    let happy: bool = true;
    let heart: char = '❤';    // char = 4-byte Unicode scalar, not 1 byte!
    println!("{a} {b} {pi} {happy} {heart}");

    // ---- Compound types ----------------------------------------------
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (i, f, c) = tup;              // destructuring
    println!("tuple parts: {i} {f} {c}, first = {}", tup.0);

    let arr: [i32; 5] = [1, 2, 3, 4, 5]; // fixed size, on the stack
    let zeros = [0; 3];                  // [0, 0, 0]
    println!("arr[2] = {}, zeros len = {}", arr[2], zeros.len());

    // ---- Control flow --------------------------------------------------
    let n = 7;
    // `if` is an EXPRESSION — it returns a value.
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");

    // loop: infinite until `break` (break can return a value!)
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 10 { break count * 2; }
    };
    println!("loop result = {result}");

    // while
    let mut fuel = 3;
    while fuel > 0 { println!("countdown {fuel}"); fuel -= 1; }

    // for over ranges & collections (the idiomatic choice)
    for i in 1..=3 { println!("for i = {i}"); }        // inclusive range
    for val in arr.iter().rev() { print!("{val} "); }  // reverse iterate
    println!();

    // ---- Functions -----------------------------------------------------
    println!("add(2, 3) = {}", add(2, 3));
}

/// The last expression (no semicolon!) is the return value.
fn add(a: i32, b: i32) -> i32 {
    a + b // expression, not statement — this IS the return
}
