use crossterm::event::KeyCode;
use crate::logger::logger::Logger;
use crate::traits::shape::Shape;

pub struct X;

impl X {
    //const RENDERED_SHAPE: &str = "\\   /\n \\ / \n  X  \n / \\ \n/   \\";
    const RENDERED_SHAPE: &str = "↓";

    pub fn new() -> X {
        X {}
    }
}

impl Shape for X {
    fn print(&self) {
        Logger::write(Self::RENDERED_SHAPE);
    }

    fn expected_key(&self) -> KeyCode {
        KeyCode::Down
    }
}