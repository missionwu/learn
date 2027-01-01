//! Exercise: Fibonacci
//!
//! The Fibonacci sequence begins with `[0, 1]`. For `n > 1`, the next number is
//! the sum of the previous two.
//!
//! Write a function `fib(n)` that calculates the nth Fibonacci number. when will
//! this function panic?

#![allow(unused)]

fn fib(n: u32) -> u32 {
    if n < 2 {
        n
    } else {
        let mut n0 = 0;
        let mut n1 = 1;
        let mut n2 = n0 + n1;

        for _ in 2..=n {
            n2 = n0 + n1;   // calculate fib(n)
            n0 = n1;        // update fib(n - 2)
            n1 = n2;        // update fib(n - 1)
        }

        n2
    }
}

fn fib_recurse(n: u32) -> u32 {
    if n < 2 {
        n
    } else {
        fib_recurse(n - 2) + fib_recurse(n - 1)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_fib() {
        assert_eq!(fib(0), 0);
        assert_eq!(fib(1), 1);
        assert_eq!(fib(2), 1);
        assert_eq!(fib(20), 6765);
    }

    #[test]
    fn test_fib_recurse() {
        assert_eq!(fib_recurse(0), 0);
        assert_eq!(fib_recurse(1), 1);
        assert_eq!(fib_recurse(2), 1);
        assert_eq!(fib_recurse(20), 6765);
    }

    #[test]
    #[should_panic]
    fn test_fib_panic() {
        fib(48);
    }
}
