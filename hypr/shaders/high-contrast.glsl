#version 300 es
precision mediump float;
in vec2 v_texcoord;
uniform sampler2D tex;
out vec4 fragColor;

void main() {
    vec4 color = texture(tex, v_texcoord);
    vec3 c = (color.rgb - 0.5) * 1.24 + 0.5;
    fragColor = vec4(clamp(c, 0.0, 1.0), color.a);
}
