//! Exercise: Counter
//!
//! In this exercise you will take a very simple data structure and make it
//! generic. It uses a `std::collections::HashMap` to keep track of what values
//! have been seen and how many times each one has appeared.
//!
//! The initial version of `Counter` is hardcoded to only work for `char` values.
//! Make the struct and its methods generic over the type of value being tracked,
//! that way `Counter` can track any type of value.
//!
//! It you finish early, try using the `entry` method to halve the number of
//! hash lookups required to implement the `count` method.

#![allow(unused)]

use std::hash::Hash;
use std::collections::HashMap;

/// Counter counts the number of times each value of type T has been seen.
struct Counter<T: Hash + Eq> {
    counts: HashMap<T, u64>,
}

impl<T: Hash + Eq> Counter<T> {
    /// Create a new Counter.
    fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    /// Count an occurence of the given value.
    fn count(&mut self, value: T) {
        if self.counts.contains_key(&value) {
            *self.counts.get_mut(&value).unwrap() += 1;
        } else {
            self.counts.insert(value, 1);
        }
    }

    /// Return the number of times the given value has been seen.
    fn times_seen(&self, value: T) -> u64 {
        self.counts.get(&value).copied().unwrap_or_default()
    }

    fn count_entry(&mut self, value: T) {
        self.counts.entry(value)
            .and_modify(| v| *v += 1)
            .or_insert(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter() {
        let mut charctr = Counter::new();
        charctr.count(' ');
        charctr.count('a');
        charctr.count('¥');
        charctr.count('a');
        println!(
            "most common character: {:?}",
            charctr.counts.keys().max_by_key(|&c| charctr.times_seen(*c))
        );

        let mut intctr = Counter::new();
        intctr.count(13);
        intctr.count(14);
        intctr.count(16);
        intctr.count(14);
        intctr.count(14);
        intctr.count(11);

        for i in 10..20 {
            println!("saw {} values equal to {}", intctr.times_seen(i), i);
        }

        let mut strctr = Counter::new();
        strctr.count("apple");
        strctr.count("orange");
        strctr.count("apple");
        println!("got {} apples", strctr.times_seen("apple"));
    }

    #[test]
    fn test_counter_entry() {
        let mut charctr = Counter::new();
        charctr.count_entry(' ');
        charctr.count_entry('a');
        charctr.count_entry('¥');
        charctr.count_entry('a');
        println!(
            "most common character: {:?}",
            charctr.counts.keys().max_by_key(|&c| charctr.times_seen(*c))
        );

        let mut intctr = Counter::new();
        intctr.count_entry(13);
        intctr.count_entry(14);
        intctr.count_entry(16);
        intctr.count_entry(14);
        intctr.count_entry(14);
        intctr.count_entry(11);

        for i in 10..20 {
            println!("saw {} values equal to {}", intctr.times_seen(i), i);
        }

        let mut strctr = Counter::new();
        strctr.count_entry("apple");
        strctr.count_entry("orange");
        strctr.count_entry("apple");
        println!("got {} apples", strctr.times_seen("apple"));
    }
}
