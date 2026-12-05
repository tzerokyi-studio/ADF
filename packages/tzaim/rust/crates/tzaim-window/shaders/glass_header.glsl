uniform sampler2D u_texture;
uniform int u_mode;
uniform vec2 u_source_size;
uniform vec2 u_screen_size;
uniform float u_capture_height;
uniform float u_header_height;
uniform float u_strength;
in vec2 v_uv;
out vec4 frag;

vec4 gather_blur(vec2 uv, vec2 step_uv) {
    vec4 sum = texture(u_texture, uv) * 0.24;
    sum += texture(u_texture, uv + vec2( step_uv.x, 0.0)) * 0.09;
    sum += texture(u_texture, uv + vec2(-step_uv.x, 0.0)) * 0.09;
    sum += texture(u_texture, uv + vec2(0.0,  step_uv.y)) * 0.09;
    sum += texture(u_texture, uv + vec2(0.0, -step_uv.y)) * 0.09;
    sum += texture(u_texture, uv + vec2( step_uv.x,  step_uv.y)) * 0.10;
    sum += texture(u_texture, uv + vec2(-step_uv.x,  step_uv.y)) * 0.10;
    sum += texture(u_texture, uv + vec2( step_uv.x, -step_uv.y)) * 0.10;
    sum += texture(u_texture, uv + vec2(-step_uv.x, -step_uv.y)) * 0.10;
    return sum;
}

float smoother(float t) {
    t = clamp(t, 0.0, 1.0);
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

void main() {
    if (u_mode == 0) {
        frag = gather_blur(v_uv, 1.5 / u_source_size);
        return;
    }
    float from_top = u_screen_size.y - gl_FragCoord.y;
    float t = clamp(from_top / u_header_height, 0.0, 1.0);
    vec2 uv = vec2(
        gl_FragCoord.x / u_screen_size.x,
        (gl_FragCoord.y - (u_screen_size.y - u_capture_height))
            / u_capture_height
    );
    vec3 media = gather_blur(uv, 0.85 / u_source_size).rgb;

    float brightness = dot(media, vec3(0.2126, 0.7152, 0.0722));
    float dark_mix = mix(0.53, 0.74, smoother((brightness - 0.35) / 0.55));
    vec3 glass = mix(media, vec3(0.025, 0.030, 0.039), dark_mix);
    glass += (1.0 - smoother(from_top / 11.0)) * vec3(0.017, 0.020, 0.023);
    float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
    glass += (grain - 0.5) * 0.004;

    float fade = smoother((t - 0.57) / 0.43);
    float opacity = clamp(0.95 * u_strength * (1.0 - fade), 0.0, 1.0);
    frag = vec4(clamp(glass, 0.0, 1.0) * opacity, opacity);
}
