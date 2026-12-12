# irond

irond is a simple macroquad-based 2D game engine. It is not intended to be a full game engine, but rather a learning
experience for game engine design.

## Requirements

`irond` requires `macroquad` to be placed as a dependency of the project to work.

## Example snippet

The following snippet spaws a ball and lets it bounce around the screen.

```rust
use irond::{Vec2, comps};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();

    irond::ready!(ctx, {
        irond::borrow_ready!(obj);

        obj.attach_comp(comps::Metadata::new("obj1"))
            .attach_comp(
                comps::Transform::new().with_position(ctx.screen_center_m())
            )
            .attach_comp(comps::CircleRenderer::new(0.5, irond::color::RED))
            .attach_comp(comps::RigidBody::new(1.0).with_acceleration(Vec2::DOWN * 9.81));
    });

    irond::mainloop!(ctx, {
        irond::borrow_for_frame!(obj);

        if irond::input::is_key_pressed(irond::input::KeyCode::Space) {
            obj.with_comp_mut(|comp: &mut comps::RigidBody| {
                comp.velocity.y = -5.0;
            });
        }
    });
}

```

## API

- `irond::main`: a mirror of `macroquad::main`. Placed at the top of the asynchronous main function.
- `irond::Vec2`: an implementation of a two-dimensional vector.
- `irond::Context`: the context of the simulation. Contains and handles scenes, active scene, background color,
  pixel-to-meter ratio, etc.
- `irond::Float`: the float type `irond` uses. Currently double-precision (`f64`).
- `irond::DEF_PIXELS_PER_METER`: the default value given to a context for the pixel-to-meter ratio.
- `irond::Scene`: the scene object that the `irond::Context` owns.
- `irond::SceneRef`: this is what's given to the user when they call `Context::new_scene()`.
- `irond::Entity`: the game object struct that the `irond::Scene` owns.
- `irond::EntityRef`: this is what's given to the user when they call `Scene::spawn_entity()`.
- `irond::color::`: mirror module of `macroquad::color::`.
- `irond::input::`: mirror module of `macroquad::input::`
- `irond::get_custom_comp!`: macro to get the custom-defined component of an entity. Given `$obj:expr, $comp:path`, it
  expands to `$obj.get_comp::<$comp>()`.
- `irond::get_comp!`: given `$obj:expr, $comp:ident`, it expands to `$obj.get_comp::<irond::comps::$comp>()`.
- `irond::borrow_for_frame!`: takes a list of objects and borrows the objects mutably for this frame. The mutable
  versions of the objects have the same name of the given variables.