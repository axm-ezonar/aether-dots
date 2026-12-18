#version 300 es
precision mediump float;

in vec2 v_texcoord;
out vec4 fragColor;
uniform sampler2D tex;

void main() {
    vec2 uv = v_texcoord;
    vec2 offset = vec2(0.0008, 0.0);
    float r = texture(tex, uv + offset).r;
    float g = texture(tex, uv).g;
    float b = texture(tex, uv - offset).b;
    vec3 col = vec3(r, g, b);

    float scan = 0.93 + 0.07 * sin(uv.y * 1080.0 * 3.14159);
    vec2 vig = uv * (1.0 - uv.yx);
    float v = clamp(pow(vig.x * vig.y * 18.0, 0.16), 0.65, 1.0);

    fragColor = vec4(col * scan * v, 1.0);
}
