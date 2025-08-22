
use rand::Rng;
use raylib::prelude::*;

mod definitions;
use definitions::Vec2;

struct MyColor {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl MyColor {
    fn new(r: f32, g: f32, b: f32, a: f32) -> MyColor {
        MyColor { r: r, g: g, b: b, a: a }
    }

    fn to_array(&self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

struct Circle {
    position: Vec2,
    color: MyColor,
    radius: f32,
}

impl Circle {
    fn new(position: Vec2, color: MyColor, radius: f32) -> Circle {
        Circle {
            position: position,
            color: color,
            radius: radius,
        }
    }
}

fn main() {
    let width  = 1500.0;
    let height = 1000.0;

    let mut rng = rand::rng();
    let (mut rl, thread) = raylib::init()
        .size(width as i32, height as i32)
        .title("Shader Testing")
        .build();

    let mut shader = rl.load_shader(&thread, None, Some("src/shader.fs"));

    let mut circles: Vec<Circle> = Vec::new();
    for _ in 0..10 {
        circles.push(
            Circle::new(
                Vec2::new(rng.random_range(0.0..width), rng.random_range(0.0..height)), 
                MyColor::new(1.0, 0.4, 0.3, 1.0), 
                rng.random_range(1.0..100.0)));
    }

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::CORNFLOWERBLUE);

        {
            let resloution = Vec2::new(width, height);
            shader.set_shader_value(
                shader.get_shader_location("u_resolution"), 
                resloution.to_array());

            for (i, circle) in circles.iter().enumerate() {
                shader.set_shader_value(
                    shader.get_shader_location(&format!("circles[{}].position", i)), 
                    circle.position.to_array());
                shader.set_shader_value(
                    shader.get_shader_location(&format!("circles[{}].color", i)), 
                    circle.color.to_array());
                shader.set_shader_value(
                    shader.get_shader_location(&format!("circles[{}].radius", i)), 
                    circle.radius);
            }

            let mut s = d.begin_shader_mode(&mut shader);
            s.draw_rectangle(0, 0, width as i32, height as i32, Color::WHITE);
        }
    }
}
