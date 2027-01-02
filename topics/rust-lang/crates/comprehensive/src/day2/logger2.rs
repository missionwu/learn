//! Exercise: Log Filter
//!
//! Building on the generic logger from this morning, implement a `Filter` that
//! uses a closure to filter log messages, sending those that pass the filtering
//! predicate to an inner logger.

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
            .push_str(&format!("[stderr] verbosity={verbosity}: {message}\n"));
    }
}

struct StdoutLogger;

impl Logger for StdoutLogger {
    fn log(&self, verbosity: u8, message: &str) {
        CONSOLE.lock().unwrap()
            .push_str(&format!("[stdout] verbosity={verbosity}: {message}\n"));
    }
}

struct Filter<F: Fn(u8, &str) -> bool, L: Logger> {
    inner: L,
    predicate: F,
}

impl<F: Fn(u8, &str) -> bool, L: Logger> Filter<F, L> {
    fn new(logger: L, predicate: F) -> Self {
        Self {
            inner: logger,
            predicate,
        }
    }
}

impl<F: Fn(u8, &str) -> bool, L: Logger> Logger for Filter<F, L> {
    fn log(&self, verbosity: u8, message: &str) {
        if (self.predicate)(verbosity, message) {
            self.inner.log(verbosity, message);
        }
    }
}

#[test]
fn test_logger2() {
    let prefix = "yikes";
    let max_verbosity = 3;

    let logger = Filter::new(StderrLogger, |_, msg| msg.contains(prefix));
    logger.log(5, "FYI");
    logger.log(1, "yikes, something went wrong");
    logger.log(2, "uhoh");
    assert_eq!(
        *CONSOLE.lock().unwrap(),
        "[stderr] verbosity=1: yikes, something went wrong\n"
    );

    let logger = Filter::new(StdoutLogger, |v, _| v <= max_verbosity);
    logger.log(5, "FYI");
    logger.log(1, "yikes, something went wrong");
    logger.log(2, "uhoh");
    assert_eq!(
        *CONSOLE.lock().unwrap(),
        concat!(
            "[stderr] verbosity=1: yikes, something went wrong\n",
            "[stdout] verbosity=1: yikes, something went wrong\n",
            "[stdout] verbosity=2: uhoh\n",
        )
    );
}
