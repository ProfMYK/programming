use imgui::{Context, FontSource};
use rand::Rng;
use raylib::{ffi::{rlShaderUniformDataType, Camera2D, Vector2}, prelude::*};
use raylib_imgui_rs::Renderer;

use crate::vector2::Vec2;

mod vector2;

fn SmoothingKernel(radius: f32, dst: f32) -> f32{
    let volume = PI as f32 * radius.powi(8) / 4.0;
    let value = (radius * radius - dst * dst).max(0.0);
    return value.powi(3) / volume;
}

fn SmoothingKernelDerivative(radius: f32, dst: f32) -> f32 {
    if dst >= radius {
        return 0.0;
    }

    let f = radius * radius - dst * dst;
    let scale = -24.0 / (PI as f32 * radius.powi(8));
    scale * dst * f * f
}

fn CalculateDensity(positions: Vec<Vec2>, point: Vec2, smoothingRadius: f32) -> f32 {
    let mut density = 0.0;
    const mass: f32 = 1000.0;

    for position in positions {
        let dst = (position - point).length();
        let influence = SmoothingKernel(smoothingRadius, dst);
        density += mass * influence;
    }

    density
}

fn ConvertDensityToPressure(density: f32, targetDensity: f32, pressureMultiplier: f32) -> f32 {
    let densityError = density - targetDensity;
    let pressure = density * pressureMultiplier;
    return pressure;
}

fn CalculatePressure(point: Vec2, positions: Vec<Vec2>, smoothingRadius: f32, targetDensity: f32, pressureMultiplier: f32) -> Vec2 {
    let mut pressure: Vec2 = Vec2::new(0.0, 0.0);
    const mass: f32 = 1000.0;

    for i in 0..positions.len() {
        let dst = (positions[i] - point).length();
        let dir: Vec2 = (positions[i] - point) / dst;
        let slope = SmoothingKernelDerivative(smoothingRadius, dst);
        let density = CalculateDensity(positions.clone(), point,  smoothingRadius);
        let the_pressure = ConvertDensityToPressure(density, targetDensity, pressureMultiplier);
        pressure += dir * -the_pressure * slope * mass / density;
    }

    return pressure;
}

fn main() {
    // Init raylib
    let mut rng = rand::rng();

    let width = 1500;
    let height = 1000;

    let (mut rl, thread) = raylib::init()
        .size(width, height)
        .title("Hello, World")
        .build();

    let mut shader = rl.load_shader(&thread, None, Some("src/density.fs"));

    let mut imgui = Context::create();
    imgui.fonts().add_font(&[FontSource::DefaultFontData { config: None }]);

    let mut renderer = Renderer::create(&mut imgui, &mut rl, &thread);

    let camera = Camera2D {
        target: Vector2 {x: 0.0, y: 0.0},
        offset: Vector2 {x: width as f32 / 2.0, y: height as f32 / 2.0},
        // offset: Vector2 {x: 0.0, y: 0.0},
        rotation: 0.0,
        zoom: 1.0,
    };

    let mut gravity = 0.0;
    let gravityMultiplier = 100.0;
    let mut collisionDamping = 0.8;

    const numberOfPoints: usize = 500;
    let mut positions:  Vec<Vec2> = Vec::new();
    let mut velocities: Vec<Vec2> = Vec::new();

    let mut particleSize = 10.0;

    let mut bounds = Vec2::new(1400.0, 900.0);

    let mut smoothingRadius = 100.0;
    let mut targetDensity = 2.0;
    let mut pressureMultiplier = 0.0;

    for _i in 0..numberOfPoints {
        let x = rng.random_range(-bounds.x as i32 / 2..bounds.x as i32 /2);
        let y = rng.random_range(-bounds.y as i32 / 2..bounds.y as i32 /2);
        positions.push(Vec2::new(x as f32, y as f32));
        velocities.push(Vec2::new(0.0, 0.0));
    }

    while !rl.window_should_close() {
        renderer.update(&mut imgui, &mut rl);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        {
            let res = [width as f32, height as f32];
            shader.set_shader_value(shader.get_shader_location("u_resolution"), res);
            shader.set_shader_value(shader.get_shader_location("u_num_particles"), numberOfPoints as i32);
            shader.set_shader_value(shader.get_shader_location("u_smoothing_radius"), smoothingRadius);
            for (i, p) in positions.iter().enumerate() {
                let loc = shader.get_shader_location(&format!("u_positions[{}]", i));
                shader.set_shader_value(loc, [p.x, p.y]);
            }
            let mut s = d.begin_shader_mode(&mut shader);
            s.draw_rectangle_v(Vector2 {x:0.0, y:0.0}, Vector2{x:width as f32,y:height as f32}, Color::WHITE);
        }


        {
            let deltaTime = d.get_frame_time();
            let mut d2d = d.begin_mode2D(camera);

            for i in 0..numberOfPoints {
                velocities[i] += Vec2::down() * gravity * deltaTime * gravityMultiplier;
                positions[i] += velocities[i] * deltaTime;

                d2d.draw_circle_v(positions[i].toVector2(), particleSize, Color::BLUE);
            }

            // Check Collision
            for i in 0..numberOfPoints {
                let halfBounds = bounds / 2.0;

                if positions[i].x.abs() + particleSize > halfBounds.x {
                    positions[i].x = (halfBounds.x - particleSize) * positions[i].x.signum();
                    velocities[i].x *= -1.0 * collisionDamping;
                } if positions[i].y.abs() + particleSize > halfBounds.y {
                    positions[i].y = (halfBounds.y - particleSize) * positions[i].y.signum();
                    velocities[i].y *= -1.0 * collisionDamping;
                }
            }


            d2d.draw_rectangle_lines(
                (-bounds.x / 2.0) as i32, (-bounds.y / 2.0) as i32, 
                bounds.x as i32, bounds.y as i32, 
                Color::GREEN);

            d2d.draw_circle_lines_v(Vector2 {x: 0.0, y: 0.0}, smoothingRadius, Color::RED);
        }

        let ui = imgui.new_frame();
        ui.text("Controllers");
        ui.slider("Gravity", -20.0, 20.0, &mut gravity);
        ui.slider("Collision Damping", 0.0, 1.0, &mut collisionDamping);
        ui.slider("Particle Size", 1.0, 100.0, &mut particleSize);
        ui.text("Bounds");
        ui.slider("X", particleSize * 2.0, 1400.0, &mut bounds.x);
        ui.slider("Y", particleSize * 2.0, 900.0, &mut bounds.y);
        ui.slider("Smoothing Radius", 1.0, 500.0, &mut smoothingRadius);
        ui.slider("Target Density", 0.0, 10.0, &mut targetDensity);
        ui.slider("Pressure Multiplier", 0.0, 500.0, &mut pressureMultiplier);
        ui.text(format!("Density: {}", CalculateDensity(positions.clone(), Vec2::new(0.0, 0.0), smoothingRadius)));

        renderer.render(&mut imgui, &mut d);
    }
}
