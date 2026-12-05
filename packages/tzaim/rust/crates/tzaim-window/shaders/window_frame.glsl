uniform vec2 u_center;
uniform float u_radius;
uniform vec2 u_frame;
uniform float u_scale;
uniform int u_mode;
out vec4 frag;

float sd_rounded_frame(vec2 p) {
    vec2 half_size = u_frame * 0.5;
    vec2 q = abs(p - half_size) - (half_size - vec2(u_radius));
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - u_radius;
}

float corner_coverage(vec2 p) {
    float d = length(p - u_center) - u_radius;
    if (d <= -0.71) return 1.0;
    if (d >=  0.71) return 0.0;
    float covered = 0.0;
    for (int y = 0; y < 8; ++y) {
        for (int x = 0; x < 8; ++x) {
            vec2 sub = (vec2(float(x), float(y)) + vec2(0.5)) / 8.0 - vec2(0.5);
            covered += 1.0 - step(u_radius, length(p + sub - u_center));
        }
    }
    return covered * (1.0 / 64.0);
}

void main() {
    if (u_mode == 0) {
        frag = vec4(0.0, 0.0, 0.0, corner_coverage(gl_FragCoord.xy));
        return;
    }

    float d = sd_rounded_frame(gl_FragCoord.xy);
    float depth_pt = -d / max(u_scale, 0.5);
    float inside = 1.0 - smoothstep(-0.25, 0.35, d);
    float hairline = 1.0 - smoothstep(0.15, 0.98, depth_pt);
    float contact = smoothstep(0.30, 0.85, depth_pt) *
                    (1.0 - smoothstep(1.10, 1.90, depth_pt));

    vec2 axis = (gl_FragCoord.xy - 0.5 * u_frame) /
                max(0.5 * u_frame, vec2(1.0));
    float illumination = clamp(0.50 + 0.34 * axis.y - 0.16 * axis.x, 0.0, 1.0);
    float lit = illumination * illumination;

    float dark_a = inside * (0.27 * hairline + 0.022 * contact);
    float light_a = inside * (0.07 + 0.33 * lit) * hairline;
    dark_a = clamp(dark_a, 0.0, 1.0);
    light_a = clamp(light_a, 0.0, 1.0);
    float alpha = light_a + dark_a * (1.0 - light_a);
    vec3 color = vec3(0.92, 0.96, 1.0) * light_a +
                 vec3(0.012, 0.018, 0.027) * dark_a * (1.0 - light_a);
    frag = vec4(color, alpha);
}
