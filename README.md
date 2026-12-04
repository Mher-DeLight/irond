# irond
irond is a simple macroquad-based 2D game engine. It is not intended to be a full game engine, but rather a learning experience for game engine design.

## Requirements
`irond` requires `macroquad` to be placed as a dependency of the project to work.

## Example snippet
The following snippet spaws a ball and lets it bounce around the screen.
```rust
use irond::{Vec2, comps};

#[irond::main("bouncing ball")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(comps::Metadata::new("obj1")) // give the object a name
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::RigidBody::new(1.0))
        .attach_comp(comps::CircleRenderer::new(0.5, irond::color::RED))
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .acceleration = Vec2::DOWN * 9.81;
    obj.borrow_mut()
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .velocity += Vec2::RIGHT * 5.0;
    obj.borrow()
        .get_comp::<comps::Metadata>()
        .unwrap()
        .print_name();

    obj.borrow_mut()
        .with_comp_mut(|comp: &mut comps::Transform| {
            comp.position = ctx.screen_center_m();
        });

    let screen_dim = ctx.screen_dimensions_m();
    const RADIUS: irond::Float = 0.5;

    ctx.update(|_dt| {
        irond::borrow_for_frame!(obj);

        let pos = obj.get_comp::<comps::Transform>().unwrap().position;
        obj.with_comp_mut(|comp: &mut comps::RigidBody| {
            if pos.y + RADIUS >= screen_dim.y {
                comp.velocity.y *= -1.0;
            }
            if pos.x + RADIUS >= screen_dim.x {
                comp.velocity.x *= -1.0;
            }
            if pos.y - RADIUS <= 0.0 {
                comp.velocity.y *= -1.0;
            }
            if pos.x - RADIUS <= 0.0 {
                comp.velocity.x *= -1.0;
            }
        });
        true // keep going
    })
    .await;
}
```

## API
- `irond::main`: a mirror of `macroquad::main`. Placed at the top of the asynchronous main function.
- `irond::Vec2`: an implementation of a two-dimensional vector.
- `irond::Context`: the context of the simulation. Contains and handles scenes, active scene, background color, pixel-to-meter ratio, etc.
- `irond::Float`: the float type `irond` uses. Currently double-precision (`f64`).
- `irond::DEF_PIXELS_PER_METER`: the default value given to a context for the pixel-to-meter ratio.
- `irond::Scene`: the scene object that the `irond::Context` owns.
- `irond::SceneRef`: this is what's given to the user when they call `Context::new_scene()`.
- `irond::Entity`: the game object struct that the `irond::Scene` owns.
- `irond::EntityRef`: this is what's given to the user when they call `Scene::spawn_entity()`.
- `irond::color::`: mirror module of `macroquad::color::`.
- `irond::input::`: mirror module of `macroquad::input::`
- `irond::get_custom_comp!`: macro to get the custom-defined component of an entity. Given `$obj:expr, $comp:path`, it expands to `$obj.get_comp::<$comp>()`.
- `irond::get_comp!`: given `$obj:expr, $comp:ident`, it expands to `$obj.get_comp::<irond::comps::$comp>()`.
- `irond::borrow_for_frame!`: takes a list of objects and borrows the objects mutably for this frame. The mutable versions of the objects have the same name of the given variables.