pub mod comps;
mod entity;
mod math;

use macroquad::window::{clear_background, next_frame};

pub struct Context {
    did_exit: bool,
    is_paused: bool,
    bg_color: macroquad::color::Color,
    scenes: Vec<entity::SceneRef>,
    next_scene_id: u64,
    active_scene_id: u64,
}
impl Context {
    pub fn new() -> Self {
        let ctx = Self {
            did_exit: true,
            is_paused: false,
            bg_color: macroquad::color::BLACK,
            scenes: Vec::new(),
            next_scene_id: 0,
            active_scene_id: 0,
        };
        ctx.new_drawing_frame();
        ctx
    }
    fn new_drawing_frame(&self) {
        clear_background(self.bg_color);
    }
    pub fn is_alive(&self) -> bool {
        self.did_exit
    }
    pub fn exit(&mut self) {
        self.did_exit = false;
    }

    pub fn is_running(&self) -> bool {
        !self.is_paused
    }
    pub fn is_paused(&self) -> bool {
        self.is_paused
    }
    pub fn pause(&mut self) {
        self.is_paused = true;
    }
    pub fn resume(&mut self) {
        self.is_paused = false;
    }

    pub fn set_active_scene_id(&mut self, new_id: u64) {
        self.active_scene_id = new_id;
    }

    async fn tick(&mut self, dt: Float) {
        if self.is_paused {
            next_frame().await;
            return;
        }

        self.new_drawing_frame();
        for scene in &self.scenes {
            if scene.borrow().id == self.active_scene_id {
                scene.borrow_mut().tick(dt);
            }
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
        while self.is_alive() {
            let dt = macroquad::time::get_frame_time() as Float;
            let keep = f(dt);

            self.tick(dt).await;

            if !keep {
                self.exit();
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
pub mod input {
    pub use macroquad::input::*;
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
macro_rules! borrow_for_frame {
    ($($arg:ident),* $(,)?) => {
        $(
            let mut $arg = $arg.borrow_mut();
        )*
    };
}
