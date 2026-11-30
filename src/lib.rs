mod entity;
mod math;
use macroquad::window::{clear_background, next_frame};

pub struct Context {
    running: bool,
    bg_color: macroquad::color::Color,
}
impl Context {
    pub fn new() -> Self {
        let ctx = Self {
            running: true,
            bg_color: macroquad::color::BLACK,
        };
        ctx.new_drawing_frame();
        ctx
    }
    fn new_drawing_frame(&self) {
        clear_background(self.bg_color);
    }
    pub fn running(&self) -> bool {
        self.running
    }
    pub async fn tick(&self) {
        self.new_drawing_frame();
        next_frame().await;
    }
}
