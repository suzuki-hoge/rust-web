use std::fmt::Display;
use std::thread;

pub mod stdout;

pub trait Logger {
    fn info<S: Display>(&self, message: S);

    fn get_thread_info() -> String {
        format!("thread {}", thread::current().name().unwrap_or("unknown"))
    }
}
