#version 300 es
precision mediump float;

in vec2 v_texcoord;
out vec4 fragColor;
uniform sampler2D tex;

void main() {
    vec4 pix = texture(tex, v_texcoord);
    // Daltonization matrix tuned for deuteranopia red-green contrast recovery.
    mat3 sim = mat3(
        0.625, 0.700, 0.000,
        0.375, 0.300, 0.300,
        0.000, 0.000, 0.700
    );
    vec3 err = pix.rgb - (sim * pix.rgb);
    vec3 corr = vec3(0.0, err.r * 0.7 + err.g, err.r * 0.7 + err.b);
    fragColor = vec4(clamp(pix.rgb + corr * 0.65, 0.0, 1.0), pix.a);
}
