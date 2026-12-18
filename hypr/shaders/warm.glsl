#version 300 es
precision mediump float;

in vec2 v_texcoord;
out vec4 fragColor;
uniform sampler2D tex;

void main() {
    vec4 pix = texture(tex, v_texcoord);
    pix.r = min(1.0, pix.r * 1.03);
    pix.g = pix.g * 0.90;
    pix.b = pix.b * 0.72;
    fragColor = pix;
}
