use rand::rngs::ThreadRng;
use rand::RngExt;
use crate::shapes::circle::Circle;
use crate::shapes::rectangle::Rect;
use crate::shapes::triangle::Triangle;
use crate::shapes::x::X;
use crate::traits::shape::Shape;

pub struct ShapeGenerator {
    rng: ThreadRng
}

impl ShapeGenerator {
    pub fn new() -> Self {
        ShapeGenerator { rng: rand::rng()}
    }

    pub fn next_shape(&mut self) -> Box<dyn Shape> {
        match self.rng.random_range(0..4) {
            0 => Box::new(Circle::new()),
            1 => Box::new(X::new()),
            3 => Box::new(Rect::new()),
            _ => Box::new(Triangle::new())
        }
    }
}