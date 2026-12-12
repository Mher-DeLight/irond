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
macro_rules! borrow_ready {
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
            // body is its own scope so that if something is borrowed by
            // borrow_for_frame!, it's destroyed after so that the engine
            // can take control of it to update it

            if !$ctx.is_alive() {
                break;
            }

            $ctx.tick($ctx.dt()).await;
        }
    };
}

// ready is just an empty scope
// this is to make sure that, when borrow_ready! is called inside,
// it doesn't borrow it during the mainloop, disallowing the scene from updating it
// rather, it leaves ownership at the end of ready! so that the engine can take control of it to update it
// this is a bit of a hack, but it works
#[macro_export]
macro_rules! ready {
    ($ctx:ident, $body:block) => {
        {
            $body
        }
    };
}