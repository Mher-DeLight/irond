#[macroquad::main("irond simulation")]
async fn main() {
    let ctx = irond::Context::new();

    while ctx.running() {
        ctx.tick().await;
    }
}
