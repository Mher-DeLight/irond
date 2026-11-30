use macroquad::window::{clear_background, next_frame};

pub struct Context {
    running: bool,
    bg_color: macroquad::color::Color,
}
impl Context {
    pub fn new() -> Self {
        Self {
            running: true,
            bg_color: macroquad::color::BLACK,
        }
    }
    pub fn running(&self) -> bool {
        self.running
    }
    pub async fn tick(&self) {
        clear_background(self.bg_color);
        next_frame().await;
    }
}
