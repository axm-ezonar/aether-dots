#version 300 es
precision mediump float;
in vec2 v_texcoord;
uniform sampler2D tex;
out vec4 fragColor;

void main() {
    vec4 color = texture(tex, v_texcoord);
    color.r = clamp(color.r * 1.04, 0.0, 1.0);
    color.g = color.g * 0.94;
    color.b = color.b * 0.72;
    fragColor = color;
}
