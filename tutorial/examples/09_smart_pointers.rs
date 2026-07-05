//! CHAPTER 09 — SMART POINTERS
//! Run me: `cargo run --example 09_smart_pointers`
//!
//! Cheat sheet:
//!   Box<T>      — heap allocation, single owner
//!   Rc<T>       — multiple owners (reference counted), single thread
//!   RefCell<T>  — mutate through a shared ref, checked AT RUNTIME
//!   Rc<RefCell<T>> — shared AND mutable (classic combo)
//!   Weak<T>     — non-owning Rc, breaks reference cycles

use std::cell::RefCell;
use std::rc::{Rc, Weak};

// Box enables RECURSIVE types (size must be known; Box is pointer-sized).
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    // ---- Box<T> -----------------------------------------------------------
    let boxed = Box::new(5); // 5 lives on the heap
    println!("boxed = {}", *boxed); // deref just like a reference

    use List::{Cons, Nil};
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("cons list = {list:?}");

    // ---- Rc<T>: shared ownership --------------------------------------------
    let shared = Rc::new(String::from("share me"));
    let owner2 = Rc::clone(&shared); // bumps a counter — NOT a deep copy
    println!("value = {shared}, ref count = {}", Rc::strong_count(&shared));
    drop(owner2);
    println!("after drop, ref count = {}", Rc::strong_count(&shared));

    // ---- RefCell<T>: interior mutability --------------------------------------
    // Borrow rules enforced at RUNTIME (panics on violation) instead of
    // compile time. Use sparingly, when the compiler can't see your logic.
    let cell = RefCell::new(vec![1, 2, 3]);
    cell.borrow_mut().push(4);            // mutable borrow through &cell!
    println!("cell = {:?}", cell.borrow());

    // ---- Rc<RefCell<T>>: shared mutable state ------------------------------------
    let account = Rc::new(RefCell::new(100));
    let atm1 = Rc::clone(&account);
    let atm2 = Rc::clone(&account);
    *atm1.borrow_mut() += 50;
    *atm2.borrow_mut() -= 30;
    println!("balance seen by all owners = {}", account.borrow());

    // ---- Weak<T>: break cycles (parent<->child without leaking) -------------------
    struct Node {
        value: i32,
        parent: RefCell<Weak<Node>>,      // child -> parent: weak (non-owning)
        children: RefCell<Vec<Rc<Node>>>, // parent -> child: strong (owning)
    }

    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    // upgrade(): Weak -> Option<Rc> (None if the parent was dropped)
    if let Some(p) = leaf.parent.borrow().upgrade() {
        println!("leaf {}'s parent is {}", leaf.value, p.value);
    }
    println!(
        "branch strong = {}, weak = {}, children = {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
        branch.children.borrow().len()
    );
}
