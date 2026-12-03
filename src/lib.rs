pub mod comps;
mod entity;
mod math;

use macroquad::window::{clear_background, next_frame};

pub struct Context {
    running: bool,
    bg_color: macroquad::color::Color,
    scenes: Vec<entity::SceneRef>,
    next_scene_id: u64,
}
impl Context {
    pub fn new() -> Self {
        let ctx = Self {
            running: true,
            bg_color: macroquad::color::BLACK,
            scenes: Vec::new(),
            next_scene_id: 0,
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
    pub fn stop(&mut self) {
        self.running = false;
    }
    async fn tick(&mut self, dt: Float) {
        self.new_drawing_frame();
        for scene in &self.scenes {
            scene.borrow_mut().tick(dt);
        }
        next_frame().await;
    }
    pub fn new_scene(&mut self) -> entity::SceneRef {
        use std::cell::RefCell;
        use std::rc::Rc;
        let id = self.next_scene_id;
        let child: entity::SceneRef = Rc::new(RefCell::new(entity::Scene::new(id)));

        self.scenes.push(child.clone());
        self.next_scene_id += 1;
        child
    }
    pub async fn update<F: Fn(math::Float) -> bool>(&mut self, f: F) {
        while self.running() {
            let dt = macroquad::time::get_frame_time() as Float;
            let keep = f(dt);

            self.tick(dt).await;

            if !keep {
                self.stop();
            }
        }
    }
}

// public api
pub use entity::Entity;
pub use entity::EntityRef;
pub use entity::Scene;
pub use entity::SceneRef;
pub use macroquad::main;
pub use math::Float;
pub use math::Vec2;
pub mod color {
    pub use macroquad::color::*;
}

#[macro_export]
macro_rules! get_custom_comp {
    ($obj:expr, $comp:path) => {
        $obj.get_comp::<$comp>()
    };
}

#[macro_export]
macro_rules! get_comp {
    ($obj:expr, $comp:ident) => {
        $obj.get_comp::<irond::comps::$comp>()
    };
}

#[macro_export]
macro_rules! borrow_mutably {
    ($($arg:ident),* $(,)?) => {
        $(
            let mut $arg = $arg.borrow_mut();
        )*
    };
}
