use crossterm::event::KeyCode;
use crate::logger::logger::Logger;
use crate::traits::shape::Shape;

pub struct Circle;

impl Circle {
    // const RENDERED_SHAPE: &str = "  ***  \n *   * \n*     *\n *   * \n  ***  ";
    const RENDERED_SHAPE: &str = "→";

    pub fn new() -> Circle {
        Circle {}
    }
}

impl Shape for Circle {
    fn print(&self) {
        Logger::write(Self::RENDERED_SHAPE);
    }

    fn expected_key(&self) -> KeyCode {
        KeyCode::Right
    }
}