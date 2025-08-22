use raylib::prelude::*;
use gl::types::*;
use std::ffi::CString;

#[repr(C)]
struct Particle {
    pos: [f32; 2],
    vel: [f32; 2],
}

const N_PARTICLES: usize = 1024;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(800, 600)
        .title("GPU Particle Simulation")
        .build();
    rl.set_target_fps(60);

    // Load OpenGL functions
    // gl::load_with(|s| rl.get_proc_address(s) as *const _);
    gl::load_with(|s| {
        let c_str = std::ffi::CString::new(s).unwrap();
        unsafe { raylib::ffi::get_proc_address(c_str.as_ptr()) as *const _ }
    });

    // Create CPU-side particle array
    let mut particles: Vec<Particle> = (0..N_PARTICLES)
        .map(|i| Particle {
            pos: [i as f32 / N_PARTICLES as f32, 0.5],
            vel: [0.0, 0.0],
        })
        .collect();

    // Create SSBO
    let mut ssbo: u32 = 0;
    unsafe {
        gl::GenBuffers(1, &mut ssbo);
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, ssbo);
        gl::BufferData(
            gl::SHADER_STORAGE_BUFFER,
            (particles.len() * std::mem::size_of::<Particle>()) as isize,
            particles.as_ptr() as *const _,
            gl::DYNAMIC_COPY,
        );
        gl::BindBufferBase(gl::SHADER_STORAGE_BUFFER, 0, ssbo);
        gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, 0);
    }

    // Compile compute shader
    let shader_source = include_str!("compute_shader.glsl");
    let program = unsafe {
        let shader = gl::CreateShader(gl::COMPUTE_SHADER);
        let c_str = CString::new(shader_source).unwrap();
        gl::ShaderSource(shader, 1, &c_str.as_ptr(), std::ptr::null());
        gl::CompileShader(shader);

        // Check compilation
        let mut success = gl::FALSE as GLint;
        gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);
        if success != gl::TRUE as GLint {
            let mut len: GLint = 0;
            gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut len);
            let mut buffer = vec![0u8; len as usize];
            gl::GetShaderInfoLog(shader, len, std::ptr::null_mut(), buffer.as_mut_ptr() as *mut i8);
            panic!("Shader compile error: {}", String::from_utf8_lossy(&buffer));
        }

        let program = gl::CreateProgram();
        gl::AttachShader(program, shader);
        gl::LinkProgram(program);
        gl::UseProgram(program);
        program
    };

    let dt: f32 = 0.016;

    while !rl.window_should_close() {
        // Dispatch compute shader
        unsafe {
            gl::UseProgram(program);
            let dt_loc = gl::GetUniformLocation(program, b"dt\0".as_ptr() as *const i8);
            gl::Uniform1f(dt_loc, dt);

            let groups = (N_PARTICLES as f32 / 256.0).ceil() as u32;
            gl::DispatchCompute(groups, 1, 1);
            gl::MemoryBarrier(gl::SHADER_STORAGE_BARRIER_BIT);
        }

        // Render particles (read back or use SSBO in GPU rendering)
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        unsafe {
            gl::BindBuffer(gl::SHADER_STORAGE_BUFFER, ssbo);
            let ptr = gl::MapBuffer(gl::SHADER_STORAGE_BUFFER, gl::READ_ONLY) as *const Particle;
            let particle_slice = std::slice::from_raw_parts(ptr, N_PARTICLES);
            for p in particle_slice {
                let x = (p.pos[0] * 800.0) as i32;
                let y = (p.pos[1] * 600.0) as i32;
                d.draw_pixel(x, y, Color::RED);
            }
            gl::UnmapBuffer(gl::SHADER_STORAGE_BUFFER);
        }
    }
}
