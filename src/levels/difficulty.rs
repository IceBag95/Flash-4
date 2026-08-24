use dialoguer::Select;
use crate::levels::level::Level;

pub enum Difficulty {
    Easy,
    Normal,
    Hard
}

impl Difficulty {
    pub fn select() -> Level {
        const EASY_LEVEL_VECTOR_LENGTH: i16 = 5;
        const EASY_LEVEL_FLASH_RATE: i16 = 1000;
        const NORMAL_LEVEL_VECTOR_LENGTH: i16 = 8;
        const NORMAL_LEVEL_FLASH_RATE: i16 = 700;
        const HARD_LEVEL_VECTOR_LENGTH: i16 = 10;
        const HARD_LEVEL_FLASH_RATE: i16 = 500;


        let options = vec!["Easy", "Normal", "Hard"];

        let selection = Select::new()
            .with_prompt("Choose your difficulty")
            .items(&options)
            .default(0)
            .interact()
            .unwrap();

        let difficulty_level = match selection {
            0 => Difficulty::Easy,
            1 => Difficulty::Normal,
            2 => Difficulty::Hard,
            _ => unreachable!(),
        };

        let (vector_length, flash_rate) = match difficulty_level {
            Difficulty::Easy => (EASY_LEVEL_VECTOR_LENGTH, EASY_LEVEL_FLASH_RATE),
            Difficulty::Normal => (NORMAL_LEVEL_VECTOR_LENGTH, NORMAL_LEVEL_FLASH_RATE),
            Difficulty::Hard => (HARD_LEVEL_VECTOR_LENGTH, HARD_LEVEL_FLASH_RATE),
        };

        Level::new(vector_length, flash_rate)
    }
}