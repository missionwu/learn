//! Exercise: Collatz Sequence
//!
//! The `Collatz Sequence` is defined as follows, for an arbitrary n[1] greater
//! then zero:
//!
//! - If n[i] is 1, then the sequence terminates at n[i].
//! - If n[i] is even, then the n[i+1] = n[i] / 2.
//! - If n[i] is odd, then the n[i+1] = 3 * n[i] + 1.
//!
//! For example, beginning with n[1] = 3:
//!
//! - 3 is odd, so n[2] = 3 * 3 + 1 = 10;
//! - 10 is even, so n[3] = 10 / 2 = 5;
//! - 5 is odd, so n[4] = 3 * 5 + 1 = 16;
//! - 16 is even, os n[5] = 16 / 2 = 8;
//! - 8 is even, so n[6] = 8 / 2 = 4;
//! - 4 is even, so n[7] = 4 / 2 = 2;
//! - 2 is even, so n[8] = 2 / 2 = 1;
//! - the sequence terminates.
//!
//! Write a function to calculate the length of the Collatz sequence for a given
//! initial `n`.

#![allow(unused)]

fn collatz_length(mut n: i32) -> i32 {
    let mut length = 0;

    loop {
        length += 1;
        if n == 1 {
            break;
        } else if n % 2 == 0 {
            n = n / 2;
        } else {
            n = 3 * n + 1;
        }
    }

    length
}

#[test]
fn test_collatz() {
    assert_eq!(collatz_length(3), 8);
    assert_eq!(collatz_length(11), 15);
}
