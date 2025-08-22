#version 330

uniform float u_smoothing_radius;
uniform int u_num_particles;
uniform vec2 u_resolution;
uniform vec2 u_positions[1000];
uniform vec2 u_densities[1000];

out vec4 fragColor;

#define M_PI 3.1415926535897932384626433832795

float SmoothingKernel(float radius, float dst) {
    if (dst >= radius) return 0.0;
    float volume = M_PI * pow(radius, 8.0) / 4.0;
    float value = radius * radius - dst * dst;
    return pow(value, 3.0) / volume;
}

float CalculateDensity(vec2 point) {
    float density = 0.0;
    const float MASS = 1000.0;
    vec2 actualPoint = vec2(-((u_resolution.x / 2) - point.x), (u_resolution.y / 2) - point.y);

    for (int i = 0; i < u_num_particles; i++) {
        vec2 position = u_positions[i];
        float dst = length(position - actualPoint);
        float influence = SmoothingKernel(u_smoothing_radius, dst);
        density += MASS * influence;
    }

    return density;
}
void main() {
    vec2 uv = gl_FragCoord.xy;
    float density = CalculateDensity(uv);
//    fragColor = vec4(uv.x, uv.y, 0.0, 1.0);
    //float t = smoothStep(0.3, 0.7, density);
    float t = clamp(density, 0.0, 1.0);
    vec3 color = mix(vec3(0.0), vec3(0.0, 0.0, 1.0), t); // black → red
    fragColor = vec4(color, 1.0);
}

