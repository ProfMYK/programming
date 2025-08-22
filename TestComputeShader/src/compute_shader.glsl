#version 430

layout(local_size_x = 256) in; // threads per work group

struct Particle {
    vec2 pos;
    vec2 vel;
};

layout(std430, binding = 0) buffer Particles {
    Particle particles[];
};

uniform float dt;

vec2 calculate_acceleration(vec2 pos) {
    vec2 center = vec2(0.5, 0.5);
    vec2 dir = normalize(center - pos);
    return dir * 0.1;
}

void main() {
    uint i = gl_GlobalInvocationID.x;
    particles[i].vel += calculate_acceleration(particles[i].pos) * dt;
    particles[i].pos += particles[i].vel * dt;
}
