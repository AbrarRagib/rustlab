//! CHAPTER 05 — ERROR HANDLING
//! Run me: `cargo run --example 05_error_handling`
//!
//! Rust has no exceptions. Instead:
//!   * panic!            — unrecoverable bugs (crash loudly)
//!   * Result<T, E>      — recoverable errors (the normal path)
//!   * the `?` operator  — beautiful error propagation

use std::fmt;
use std::num::ParseIntError;

fn main() {
    // ---- Result<T, E> ------------------------------------------------------
    let good: Result<i32, ParseIntError> = "42".parse();
    let bad: Result<i32, ParseIntError> = "4x2".parse();
    println!("good = {good:?}");
    println!("bad  = {bad:?}");

    // Handle with match:
    match bad {
        Ok(n) => println!("parsed {n}"),
        Err(e) => println!("could not parse: {e}"),
    }

    // Or with combinators:
    let n = "7".parse::<i32>().map(|x| x * 10).unwrap_or(0);
    println!("combinator result = {n}");

    // ---- The `?` operator: propagate errors upward --------------------------
    match sum_of_two("3", "4") {
        Ok(s) => println!("sum = {s}"),
        Err(e) => println!("error: {e}"),
    }
    println!("sum_of_two(\"3\", \"oops\") = {:?}", sum_of_two("3", "oops"));

    // ---- Custom error types ---------------------------------------------------
    println!("divide(10, 2)  = {:?}", divide(10.0, 2.0));
    println!("divide(10, 0)  = {:?}", divide(10.0, 0.0));
    println!("sqrt(-4)       = {:?}", checked_sqrt(-4.0));

    // ---- When to panic ----------------------------------------------------------
    // Use panic!/unwrap/expect for bugs & impossible states, not user errors.
    let cfg: Option<&str> = Some("dark");
    let theme = cfg.expect("config must be loaded before use"); // ok: invariant
    println!("theme = {theme}");
}

/// `?` unwraps Ok, or RETURNS the Err early. Compare with try/catch — but
/// visible in the type signature and checked by the compiler.
fn sum_of_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?; // on error: return Err(e) immediately
    let b: i32 = b.parse()?;
    Ok(a + b)
}

/// A custom error enum — the idiomatic pattern for library code.
#[derive(Debug, PartialEq)]
enum MathError {
    DivisionByZero,
    NegativeSqrt,
}

// Implementing Display makes errors printable with {} and user-friendly.
impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MathError::DivisionByZero => write!(f, "attempted to divide by zero"),
            MathError::NegativeSqrt => write!(f, "square root of a negative number"),
        }
    }
}

impl std::error::Error for MathError {}

fn divide(a: f64, b: f64) -> Result<f64, MathError> {
    if b == 0.0 { Err(MathError::DivisionByZero) } else { Ok(a / b) }
}

fn checked_sqrt(x: f64) -> Result<f64, MathError> {
    if x < 0.0 { Err(MathError::NegativeSqrt) } else { Ok(x.sqrt()) }
}
