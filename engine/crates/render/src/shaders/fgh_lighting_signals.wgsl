// District G & H lighting / signal shader.
// Modes:
//   0 = G2 phone-bank ringing lamp sequence (amber/red alternating bank indicators) — OPAQUE
//   1 = H4 alternating warehouse row lighting voltage drop (drives INF10 Shadow movement) — OPAQUE
//   2 = Overhead cable-walk silhouette rim glow (G1-G3 figure-eight & H3-G1 truss) — ALPHA BLEND (SrcAlpha, OneMinusSrcAlpha)

struct FghSignalParams {
    view_projection: mat4x4f,
    eye_time: vec4f,          // xyz = eye pos, w = time_s
    color_a: vec4f,           // rgb = active lamp color, a = intensity
    color_b: vec4f,           // rgb = secondary/warning color, a = rim_power
    signal_state: vec4f,      // x = mode (0,1,2), y = active_index, z = voltage_drop [0..1], w = freq_hz
};

@group(0) @binding(0) var<uniform> params: FghSignalParams;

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
fn fgh_signal_vertex(in: VertexInput) -> VertexOutput {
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
    out.world_normal = safe_normalize(nmat * in.normal, vec3f(0.0, 1.0, 0.0));
    return out;
}

@fragment
fn fgh_signal_fragment(in: VertexOutput) -> @location(0) vec4f {
    let mode = u32(round(clamp(params.signal_state.x, 0.0, 2.0)));
    let t = params.eye_time.w;
    let freq = max(params.signal_state.w, 0.5);

    if mode == 0u {
        // G2 ringing lamp cadence: sharp twin-ring pulse cycling by active_index
        let phase = fract(t * freq * 0.5 + params.signal_state.y * 0.33);
        let ring = smoothstep(0.05, 0.14, phase) * (1.0 - smoothstep(0.24, 0.30, phase))
                 + smoothstep(0.36, 0.44, phase) * (1.0 - smoothstep(0.54, 0.62, phase));
        let radial = 1.0 - smoothstep(0.18, 0.88, length(in.uv * 2.0 - vec2f(1.0, 1.0)));
        let col = mix(params.color_b.rgb * 0.25, params.color_a.rgb, clamp(ring, 0.0, 1.0));
        return vec4f(col * params.color_a.a * (0.45 + 0.55 * radial), 1.0);
    }

    if mode == 1u {
        // H4 alternating row voltage drop with subtle fluorescent flicker
        let drop = clamp(params.signal_state.z, 0.0, 1.0);
        let row_phase = sin(in.world_pos.x * 0.35 + t * freq * 2.2) * 0.5 + 0.5;
        let flicker = 0.86 + 0.14 * sin(t * 29.0 + in.world_pos.z * 3.1) * drop;
        let row_on = mix(1.0, smoothstep(0.32, 0.68, row_phase), drop);
        let col = mix(params.color_b.rgb * 0.12, params.color_a.rgb, row_on * flicker);
        return vec4f(col * params.color_a.a, 1.0);
    }

    // Mode 2: Overhead cable-walk silhouette rim glow
    let v = safe_normalize(params.eye_time.xyz - in.world_pos, vec3f(0.0, 0.0, 1.0));
    let n = safe_normalize(in.world_normal, vec3f(0.0, 1.0, 0.0));
    let rim = pow(max(1.0 - clamp(dot(n, v), 0.0, 1.0), 1e-4), max(params.color_b.a, 1.5));
    let rgb = mix(params.color_b.rgb * 0.15, params.color_a.rgb, rim);
    return vec4f(rgb * params.color_a.a, clamp(rim * 0.92 + 0.08, 0.0, 1.0));
}
