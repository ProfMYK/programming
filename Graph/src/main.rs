use raylib::prelude::*;

fn main() {
    let width  = 1500.0;
    let height = 1000.0;

    let (mut rl, thread) = raylib::init()
        .size(width as i32, height as i32)
        .title("Graph")
        .build();

    let mut shader = rl.load_shader(&thread, None, Some("src/shader.fs"));
    
    let mut a = 0.5;

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        {
            shader.set_shader_value(shader.get_shader_location("u_resolution"), [width, height]);
            shader.set_shader_value(shader.get_shader_location("u_a"), a);

            let mut s = d.begin_shader_mode(&mut shader);
            s.draw_rectangle(0, 0, width as i32, height as i32, Color::WHITE);
        }
    }
}
