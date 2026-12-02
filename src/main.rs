#[macroquad::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();

    while ctx.running() {
        let mut obj = obj.borrow_mut();
        println!("{}", obj.id);

        ctx.stop();
        ctx.tick().await;
    }
}
