#version 300 es
precision mediump float;

in vec2 v_texcoord;
out vec4 fragColor;
uniform sampler2D tex;

void main() {
    vec4 pix = texture(tex, v_texcoord);
    float lum = dot(pix.rgb, vec3(0.2126, 0.7152, 0.0722));
    float maxC = max(pix.r, max(pix.g, pix.b));
    float minC = min(pix.r, min(pix.g, pix.b));
    float sat = maxC - minC;
    // Selective saturation boost avoids clipping already-vivid primaries.
    float boost = 0.22 * (1.0 - sat);
    pix.rgb = clamp(mix(vec3(lum), pix.rgb, 1.0 + boost), 0.0, 1.0);
    fragColor = pix;
}
