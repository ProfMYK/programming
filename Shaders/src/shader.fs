#version 330

uniform vec2 u_resolution;

out vec4 fragColor;

struct Circle {
    vec2 position;
    vec4 color;
    float radius;
};

uniform Circle circles[10];

void main() {
    vec2 pos = gl_FragCoord.xy;
    vec2 uv = pos / u_resolution;

    
    fragColor = vec4(0.0, 0.0, 0.0, 1.0);

    for (int i = 0; i < 10; i++) {
        Circle circle = circles[i];

        float dst = distance(circle.position, pos);
        if (dst <= circle.radius) {
            fragColor = vec4(circle.color.xyz, (circle.radius / dst));
        } 
    }

}
