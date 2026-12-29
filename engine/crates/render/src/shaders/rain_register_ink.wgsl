// District J (S04 Rain Register) bleeding blue ink & translucent wet census sheet shader.
// Modes:
//   0 = Wet census sheet draped on slatted bakery vent rack (ink runs along vertex blue channel)
//   1 = Dried sheet inside folio (stable crisp ink, opaque paper)

struct RainInkParams {
    view_projection: mat4x4f,
    eye_time: vec4f,      // xyz = eye pos, w = time_s
    paper_color: vec4f,   // rgb = warm cream paper, a = translucency
    ink_color: vec4f,     // rgb = cobalt census ink, a = wetness [0..1]
    state: vec4f,         // x = mode (0,1), y = bleed_progress [0..1], z = backlight, w = unused
};

@group(0) @binding(0) var<uniform> params: RainInkParams;

struct VertexInput {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) model_0: vec4f,
    @location(4) model_1: vec4f,
    @location(5) model_2: vec4f,
    @location(6) model_3: vec4f,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) world_pos: vec3f,
    @location(2) world_normal: vec3f,
};

fn safe_normalize(v: vec3f, fallback: vec3f) -> vec3f {
    let len2 = dot(v, v);
    if len2 > 1e-8 {
        return v * inverseSqrt(len2);
    }
    return fallback;
}

@vertex
fn rain_ink_vertex(in: VertexInput) -> VertexOutput {
    let model = mat4x4f(in.model_0, in.model_1, in.model_2, in.model_3);
    let world = (model * vec4f(in.position, 1.0)).xyz;
    let a = in.model_0.xyz;
    let b = in.model_1.xyz;
    let c = in.model_2.xyz;
    let nmat = mat3x3f(a / max(dot(a, a), 1e-6), b / max(dot(b, b), 1e-6), c / max(dot(c, c), 1e-6));

    var out: VertexOutput;
    out.clip_pos = params.view_projection * vec4f(world, 1.0);
    out.uv = in.uv;
    out.world_pos = world;
    out.world_normal = safe_normalize(nmat * in.normal, vec3f(0.0, 0.0, 1.0));
    return out;
}

@fragment
fn rain_ink_fragment(in: VertexOutput) -> @location(0) vec4f {
    let mode = u32(round(clamp(params.state.x, 0.0, 1.0)));
    let wet = clamp(params.ink_color.a, 0.0, 1.0);
    let bleed = clamp(params.state.y, 0.0, 1.0);
    let rows = smoothstep(0.42, 0.56, abs(fract(in.uv.y * 12.0) - 0.5));

    if mode == 1u {
        let rgb = mix(params.paper_color.rgb, params.ink_color.rgb, (1.0 - rows) * 0.78);
        return vec4f(rgb, 1.0);
    }

    // Mode 0: Wet bleeding ink + warm vent backlight translucency + wet paper sheen
    let t = params.eye_time.w;
    let n = safe_normalize(in.world_normal, vec3f(0.0, 0.0, 1.0));
    let v = safe_normalize(params.eye_time.xyz - in.world_pos, vec3f(0.0, 0.0, 1.0));
    let sheen = pow(max(1.0 - abs(dot(n, v)), 1e-4), 3.0) * wet * 0.22;
    let streak = sin(in.uv.x * 28.0 + sin(in.uv.y * 6.0 + t * 0.35 * wet) * 1.4) * 0.5 + 0.5;
    let drip = smoothstep(0.1, 0.9, in.uv.y + bleed * 0.45 * streak) * wet;
    let ink_mask = clamp((1.0 - rows) * (0.65 - bleed * 0.25) + drip * 0.35, 0.0, 1.0);
    let backlit = params.paper_color.rgb * (1.0 + params.state.z * wet * 0.42);
    let rgb = mix(backlit, params.ink_color.rgb, ink_mask) + vec3f(sheen);
    let alpha = mix(1.0, params.paper_color.a, wet * 0.55);
    return vec4f(rgb, clamp(alpha, 0.35, 1.0));
}
