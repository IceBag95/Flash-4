use crossterm::event::KeyCode;
use crate::logger::logger::Logger;
use crate::traits::shape::Shape;

pub struct Rect;

impl Rect {
    //const RENDERED_SHAPE: &str = "########\n#      #\n#      #\n########";
    const RENDERED_SHAPE: &str = "←";
    pub  fn new() -> Rect {
        Rect {}
    }
}

impl Shape for Rect {
    fn print(&self) {
        Logger::write(Self::RENDERED_SHAPE);
    }

    fn expected_key(&self) -> KeyCode {KeyCode::Left}
}