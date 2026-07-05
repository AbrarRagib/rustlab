//! CHAPTER 06 — GENERICS & TRAITS
//! Run me: `cargo run --example 06_generics_traits`
//!
//! Generics = write code once for many types (zero runtime cost!).
//! Traits   = shared behavior, like interfaces but more powerful.

use std::fmt::Display;

// ---- A generic function with a trait BOUND --------------------------------
// "T can be any type, as long as it can be ordered."
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest { largest = item; }
    }
    largest
}

// ---- Generic struct ---------------------------------------------------------
struct Pair<T> {
    first: T,
    second: T,
}

impl<T: Display + PartialOrd> Pair<T> {
    fn show_larger(&self) {
        if self.first >= self.second {
            println!("larger = {}", self.first);
        } else {
            println!("larger = {}", self.second);
        }
    }
}

// ---- Defining a trait --------------------------------------------------------
trait Describe {
    fn name(&self) -> String;

    // Default method — implementors get this for free (and may override it).
    fn describe(&self) -> String {
        format!("<{}>", self.name())
    }
}

struct Dog;
struct Robot { id: u32 }

impl Describe for Dog {
    fn name(&self) -> String { "Dog".into() }
    fn describe(&self) -> String { "a very good boy 🐕".into() } // override
}

impl Describe for Robot {
    fn name(&self) -> String { format!("Robot #{}", self.id) } // keep default describe()
}

// Trait as parameter — two equivalent spellings:
fn print_desc(item: &impl Describe) { println!("{}", item.describe()); }
fn print_desc_generic<T: Describe>(item: &T) { println!("{}", item.describe()); }

// `where` clause: same thing, tidier when bounds pile up.
fn compare_and_print<T>(a: T, b: T)
where
    T: Display + PartialOrd,
{
    let bigger = if a > b { &a } else { &b };
    println!("bigger of {a}, {b} is {bigger}");
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    let words = vec!["apple", "zebra", "mango"];
    println!("largest number = {}", largest(&numbers)); // same fn...
    println!("largest word   = {}", largest(&words));   // ...different types!

    Pair { first: 5, second: 9 }.show_larger();

    print_desc(&Dog);
    print_desc_generic(&Robot { id: 7 });

    compare_and_print(2.5, 1.5);

    // ---- Static vs dynamic dispatch ---------------------------------------
    // Vec<Box<dyn Trait>> lets DIFFERENT concrete types live in one collection.
    let squad: Vec<Box<dyn Describe>> = vec![Box::new(Dog), Box::new(Robot { id: 1 })];
    for member in &squad {
        println!("squad member: {}", member.describe()); // resolved at runtime (vtable)
    }

    // ---- Deriving standard traits — free superpowers -------------------------
    #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
    struct Version(u32, u32);
    let mut versions = vec![Version(1, 2), Version(0, 9), Version(1, 0)];
    versions.sort(); // works because we derived Ord!
    println!("sorted versions: {versions:?}");
}
