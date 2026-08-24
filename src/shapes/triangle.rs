use crossterm::event::KeyCode;
use crate::logger::logger::Logger;
use crate::traits::shape::Shape;

pub struct Triangle;

impl Triangle {
    // const RENDERED_SHAPE: &str = "   /\\   \n  /  \\  \n /    \\ \n/______\\";
    const RENDERED_SHAPE: &str = "↑";

    pub  fn new() -> Triangle {
        Triangle {}
    }
}

impl Shape for Triangle {
    fn print(&self) {
        Logger::write(Self::RENDERED_SHAPE);
    }

    fn expected_key(&self) -> KeyCode {
        KeyCode::Up
    }
}