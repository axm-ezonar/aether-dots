#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float progress;
    float mode;
    float aspect;
};

layout(binding = 1) uniform sampler2D oldTex;
layout(binding = 2) uniform sampler2D newTex;

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

void main() {
    vec2 uv = qt_TexCoord0;
    float t = clamp(progress, 0.0, 1.0);

    vec4 cOld = texture(oldTex, uv);
    vec4 cNew = texture(newTex, uv);
    float mask = t;
    float edgeGlow = 0.0;

    if (mode < 0.5) {
        vec2 p = uv - vec2(0.5);
        p.x *= aspect;
        float dist = length(p);
        float maxR = length(vec2(0.5 * aspect, 0.5)) + 0.12;
        float radius = t * maxR;
        mask = 1.0 - smoothstep(radius - 0.08, radius + 0.08, dist);
        edgeGlow = exp(-pow((dist - radius) / 0.028, 2.0)) * sin(t * 3.14159) * 0.16;
        vec2 dir = normalize(p + vec2(0.0001));
        cNew = texture(newTex, clamp(uv - dir * edgeGlow * 0.03, 0.0, 1.0));
    } else if (mode < 1.5) {
        float wave = sin(uv.y * 10.0 + t * 6.0) * 0.035;
        float diag = (uv.x * 0.72 + uv.y * 0.28) + wave;
        float pos = t * 1.24 - 0.12;
        mask = 1.0 - smoothstep(pos - 0.07, pos + 0.07, diag);
        edgeGlow = exp(-pow((diag - pos) / 0.03, 2.0)) * sin(t * 3.14159) * 0.14;
    } else if (mode < 2.5) {
        vec2 cell = floor(uv * vec2(96.0 * aspect, 96.0));
        float n = hash21(cell) * 0.55 + (uv.x * 0.25 + uv.y * 0.20);
        mask = smoothstep(n - 0.18, n + 0.18, t * 1.18);
    }

    vec4 blended = mix(cOld, cNew, mask);
    blended.rgb += vec3(edgeGlow);
    fragColor = blended * qt_Opacity;
}
