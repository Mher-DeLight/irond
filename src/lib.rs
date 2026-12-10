pub mod comps;
mod context;
mod entity;
mod math;
pub mod types;

pub use context::Context;
pub use entity::Entity;
pub use entity::EntityRef;
pub use entity::Scene;
pub use entity::SceneRef;
pub use macroquad::main;
pub use math::DEF_PIXELS_PER_METER;
pub use math::Vec2;
pub use types::Float;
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

#[macro_export]
macro_rules! mainloop {
    ($ctx:ident, $body:block) => {
        loop {
            {
                $body
            };

            $ctx.tick($ctx.dt()).await;

            if !$ctx.is_alive() {
                break;
            }
        }
    };
}
