use imgui::{Context, FontSource};
use raylib::prelude::*;
use raylib_imgui_rs::Renderer;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Int2 {
    x: i32,
    y: i32,
}

impl Int2 {
    fn new(x: i32, y: i32) -> Int2 {
        Int2 {x: x, y: y}
    }
}

fn main() {
    const W: usize = 1500;
    const H: usize = 1000;

    fn new(a: i32) -> Int2 {
        Int2 {x: a, y: a}
    }
    let (mut rl, thread) = raylib::init()
        .size(W as i32, H as i32)
        .title("Shader Testing")
        .build();

    let mut imgui = Context::create();
    imgui.fonts().add_font(&[FontSource::DefaultFontData { config: None }]);

    let mut renderer = Renderer::create(&mut imgui, &mut rl, &thread);

    let square_length: usize = 100;

    let squares_rows: usize = W / square_length;
    let squares_cols: usize = H / square_length;
    let mut walls:  Vec<Vec<i32>> = vec![vec![0; squares_cols]; squares_rows];
    let mut values: Vec<Vec<f32>> = vec![vec![0.0; squares_cols]; squares_rows];

    let gap = 1;

    let mut start_pos = Int2::new(-1, -1);
    let mut end_pos = Int2::new(-1, -1);
    let mut start_or_end = true;
    
    while !rl.window_should_close() {
        renderer.update(&mut imgui, &mut rl);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::GRAY);

        let mouse_pos = d.get_mouse_position();
        let mouse = Int2::new(mouse_pos.x as i32 / square_length as i32, mouse_pos.y as i32 / square_length as i32);

        for x in 0..squares_rows {
            for y in 0..squares_cols {
                let mut color = Color::WHITE;
                
                let pos = Int2::new(x as i32, y as i32);
                if mouse == pos {
                    color = Color::GRAY;
                }

                if pos == start_pos {
                    color = Color::BLUE;
                } else if pos == end_pos {
                    color = Color::RED;
                } else if walls[x][y] == 1 {
                    color = Color::GRAY;
                } else if walls[x][y] == 2 {
                    color = Color::LIME;
                }


                let sx = (square_length * x) as i32;
                let sy = (square_length * y) as i32;
                d.draw_rectangle(
                    sx, sy, 
                    square_length as i32 - gap, square_length as i32 - gap, color);

                if walls[x][y] == 2 {
                    let text = values[x][y].to_string();
                    let text_width = d.measure_text(&text, 30);
                    let cx = sx + (square_length as i32 - text_width) / 2;
                    let cy = sy + (square_length as i32 - 30) / 2;
                    d.draw_text(&text, cx, cy, 30, Color::BLACK);
                }
            }
        }

        if d.get_key_pressed().is_some_and(|key| key == KeyboardKey::KEY_S) {
            start_or_end = !start_or_end;
        }

        if d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) && start_or_end && mouse != end_pos {
            start_pos.x = mouse.x;
            start_pos.y = mouse.y;
        }

        if d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) && !start_or_end && mouse != start_pos {
            end_pos.x = mouse.x;
            end_pos.y = mouse.y;
        }

        if d.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT) && 
            mouse != start_pos && mouse != end_pos {
            walls[mouse.x as usize][mouse.y as usize] = 2;
        }

        let ui = imgui.new_frame();
        ui.text("To switch from start or end, press the 'S' key on the keyboard.");

        renderer.render(&mut imgui, &mut d);
    }
}
