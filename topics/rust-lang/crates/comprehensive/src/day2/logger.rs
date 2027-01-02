//! Exercise: Logger Trait
//!
//! Let's design a simple logging utility, using a trait `Logger` with a `log`
//! method. Code that might log its progress can then take an `&impl Logger`.
//! In testing, this might put messages in the `String`, while in a production
//! build it would send messages to a log server.
//!
//! However, the `StderrLogger` given below logs all messages, regardless of
//! verbosity. Your task is to write a `VerbosityFilter` type that will ignore
//! messages above a maximum verbosity.
//!
//! This is a common pattern: a struct wrapping a trait implementation and
//! implementing that same trait, adding behavior in the process.

#![allow(unused)]

use std::sync::Mutex;

static CONSOLE: Mutex<String> = Mutex::new(String::new());

trait Logger {
    /// Log a message at the given verbosity level.
    fn log(&self, verbosity: u8, message: &str);
}

struct StderrLogger;

impl Logger for StderrLogger {
    fn log(&self, verbosity: u8, message: &str) {
        CONSOLE.lock().unwrap()
            .push_str(&format!("verbosity={verbosity}: {message}\n"));
    }
}

/// Only log messages up to the given verbosity level.
struct VerbosityFilter {
    max_verbosity: u8,
    inner: StderrLogger,
}

impl Logger for VerbosityFilter {
    fn log(&self, verbosity: u8, message: &str) {
        if self.max_verbosity >= verbosity {
            self.inner.log(verbosity, message);
        }
    }
}

#[test]
fn test_verbosity_filter() {
    let logger = VerbosityFilter {
        max_verbosity: 3,
        inner: StderrLogger,
    };
    logger.log(5, "FYI");
    logger.log(2, "Uhoh");

    assert_eq!(
        *CONSOLE.lock().unwrap(),
        "verbosity=2: Uhoh\n"
    );
}
