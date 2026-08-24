use std::io;
use std::io::Write;

pub struct Logger;

impl Logger {
    pub fn write(str: &str) {
        print!("{}\r\n", str);
        io::stdout().flush().unwrap();
    }
}