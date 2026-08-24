use crate::rng::shape_generator::ShapeGenerator;
use crate::traits::shape::Shape;

pub struct Level {
    shape_list: Vec<Box<dyn Shape>>,
    flash_rate: i16,
}

impl Level {

    const VECTOR_LENGTH_INCREASE: i16 = 1;
    const FLASH_RATE_INCREASE: i16 = 100;

    pub fn new(vector_length: i16, flash_rate: i16) -> Level {
        Level {
            shape_list: Self::create_new_vector(vector_length as usize),
            flash_rate
        }
    }

    pub fn get_shape_list(&self) -> &Vec<Box<dyn Shape>> {
        &self.shape_list
    }

    pub fn get_mutable_shape_list(&mut self) -> &mut Vec<Box<dyn Shape>> {
        &mut self.shape_list
    }

    pub fn get_flash_rate(&self) -> i16 {
        self.flash_rate
    }

    pub fn next_level(&mut self){
        let current_shape_list_size = self.shape_list.len();
        self.shape_list = Self::create_new_vector(current_shape_list_size + Self::VECTOR_LENGTH_INCREASE as usize);
        if self.flash_rate > 300 {
            self.flash_rate -= Self::FLASH_RATE_INCREASE; // notice that -= because to increase the rate you have to decrease the time delay between flashes
        }
    }

    fn create_new_vector(vector_length: usize) -> Vec<Box<dyn Shape>> {
        let mut level_vector = Vec::with_capacity(vector_length);
        let mut shape_generator = ShapeGenerator::new();

        for _ in 0..vector_length {
            level_vector.push(shape_generator.next_shape());
        }

        level_vector
    }
}
