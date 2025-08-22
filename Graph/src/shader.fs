#version 330

uniform vec2 u_resolution;
uniform float u_a;

out vec4 fragColor;

float function(int x) {
    return u_a * x * x;
}

void main() {
    vec2 uv = gl_FragCoord.xy / u_resolution;
    fragColor = vec4(0.0, 0.0, 0.0, 1.0);
    int x = int(gl_FragCoord.x - u_resolution.x / 2);
    int y = int(function(x));
    int nextY = int(function(x + 1));
    int pixelY = int(gl_FragCoord.y - u_resolution.y / 2);
    if (pixelY <= max(y, nextY) && pixelY > min(y, nextY)) {
        fragColor = vec4(0.9, 0.9, 0.9, 1.0);
    }
}
