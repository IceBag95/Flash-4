use std::thread;
use std::time::Duration;
use crate::levels::level::Level;
use crate::levels::difficulty::Difficulty;
use std::sync::mpsc;
use crossterm::event::{self, Event};
use crossterm::terminal;
use crate::logger::logger::Logger;

pub struct App {
    game_over: bool,
    level: Level,
    round: i32,
}

impl App {
    const GAP_MS: u64 = 500;

    pub fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn set_game_over(&mut self) {
        self.game_over = true;
    }

    pub fn run() {

        let mut app = App {
            game_over: false,
            level: Difficulty::select(),
            round: 1,
        };

        terminal::enable_raw_mode().unwrap();

        loop {

            app.run_game_loop();

            if app.is_game_over() {
                Logger::write("\n\r\n\rWrong input!\n\r\n\rGame over");
                break;
            }

            app.level.next_level();
            app.round += 1;
        }

        terminal::disable_raw_mode().unwrap();
    }

    fn run_game_loop(&mut self) {
        let flash_duration = Duration::from_millis(self.level.get_flash_rate() as u64);
        let gap_duration = Duration::from_millis(Self::GAP_MS as u64);

        for shape in self.level.get_shape_list() {

            Self::clear_terminal();
            Logger::write(String::from("Level: ".to_owned() + self.round.to_string().as_str()).as_str());

            // Clear any stale keypresses left over from the previous round
            while event::poll(Duration::from_millis(0)).unwrap() {
                let _ = event::read().unwrap();
            }

            shape.print();

            // Create one thread for printing the shape and one for capturing the input
            // Here we initialize the transmitter and receiver needed for the threads
            // One transmitter is created and then cloned for each thread for that thread to be able to write in a common "box"
            // One receiver created and assigned to the thread that all will join into, so that it can read what was written by the threads inthe box
            let (tx, rx) = mpsc::channel();
            let tx_clone = tx.clone();
            let flash_duration_copy = flash_duration.clone();

            let input = thread::spawn(move || {
                let result = if event::poll(flash_duration_copy).unwrap() {
                    if let Event::Key(key_event) = event::read().unwrap() {
                        Some(key_event.code)
                    } else {
                        None
                    }
                } else {
                    None
                };

                tx_clone.send(result).unwrap();
            });

            input.join().unwrap();

            let pressed_key = rx.recv().unwrap();

            if pressed_key != Some(shape.expected_key()) {
                self.set_game_over();
                return;
            }

            Self::clear_terminal();
            Logger::write(String::from("Level: ".to_owned() + self.round.to_string().as_str()).as_str());
            thread::sleep(gap_duration);
        }
    }

    fn clear_terminal() {
        print!("\x1B[2J\x1B[3J\x1B[1;1H"); // "clear" command ansi sequence with scroll history wiped out
    }
}