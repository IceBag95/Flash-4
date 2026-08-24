use crossterm::event::KeyCode;

pub trait Shape {
    fn print(&self);

    fn expected_key(&self) -> KeyCode;
}
