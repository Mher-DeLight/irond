use crate::math::{DEF_PIXELS_PER_METER, Float};
use crate::types::SceneId;
use crate::{entity, math};
use macroquad::window::{clear_background, next_frame};

pub struct Context {
    did_exit: bool,
    pub is_paused: bool,
    pub bg_color: macroquad::color::Color,
    scenes: Vec<entity::SceneRef>,
    next_scene_id: SceneId,
    pub active_scene_id: SceneId,
    pub pixels_per_meter: Float,
    on_scene_change_func: Box<dyn Fn(SceneId, SceneId) -> ()>,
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
            pixels_per_meter: DEF_PIXELS_PER_METER,
            on_scene_change_func: Box::new(|_from, _to| {}),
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

    pub fn set_active_scene_id(&mut self, new_id: SceneId) {
        (self.on_scene_change_func)(self.active_scene_id, new_id);
        self.active_scene_id = new_id;
    }

    pub fn set_pixels_per_meter(&mut self, pixels_per_meter: Float) {
        assert!(pixels_per_meter.is_finite() && pixels_per_meter > 0.0);
        self.pixels_per_meter = pixels_per_meter;
    }

    pub fn screen_height_px() -> Float {
        macroquad::window::screen_height() as Float
    }
    pub fn screen_width_px() -> Float {
        macroquad::window::screen_width() as Float
    }
    pub fn screen_center_px() -> math::Vec2 {
        math::Vec2::new(
            Self::screen_width_px() / 2.0,
            Self::screen_height_px() / 2.0,
        )
    }
    pub fn screen_dimensions_px() -> math::Vec2 {
        math::Vec2::new(Self::screen_width_px(), Self::screen_height_px())
    }

    pub fn screen_height_m(&self) -> Float {
        Context::screen_height_px() / self.pixels_per_meter
    }
    pub fn screen_width_m(&self) -> Float {
        Context::screen_width_px() / self.pixels_per_meter
    }
    pub fn screen_center_m(&self) -> math::Vec2 {
        math::Vec2::new(self.screen_width_m() / 2.0, self.screen_height_m() / 2.0)
    }
    pub fn screen_dimensions_m(&self) -> math::Vec2 {
        math::Vec2::new(self.screen_width_m(), self.screen_height_m())
    }

    pub async fn tick(&mut self, dt: Float) {
        if self.is_paused {
            next_frame().await;
            return;
        }

        self.new_drawing_frame();
        for scene in &self.scenes {
            if scene.borrow().id == self.active_scene_id {
                scene
                    .borrow_mut()
                    .tick_with_scale(dt, self.pixels_per_meter);
            }
        }
        next_frame().await;
    }
    pub fn new_scene(&mut self) -> entity::SceneRef {
        use std::cell::RefCell;
        use std::rc::Rc;
        let id: SceneId = self.next_scene_id;
        let child: entity::SceneRef = Rc::new(RefCell::new(entity::Scene::new(id)));

        self.scenes.push(child.clone());
        self.next_scene_id += 1;
        child
    }
    pub async fn update<F: FnMut(math::Float) -> bool>(&mut self, mut f: F) {
        while self.is_alive() {
            let dt = macroquad::time::get_frame_time() as Float;
            let keep = f(dt);

            self.tick(dt).await;

            if !keep {
                self.exit();
            }
        }
    }
    pub fn dt(&self) -> Float {
        macroquad::time::get_frame_time() as Float
    }
    pub fn on_scene_change<F: Fn(SceneId, SceneId) -> () + 'static>(&mut self, func: F) {
        self.on_scene_change_func = Box::new(func);
    }
}
