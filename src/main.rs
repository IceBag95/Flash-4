use crate::app::app::App;

pub mod traits;
pub mod shapes;
pub mod app;
pub mod levels;
pub mod rng;
pub mod logger;

fn main() {
    App::run();
}
