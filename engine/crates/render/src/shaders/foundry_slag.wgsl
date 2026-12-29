// District H (H3 Casting Floor & B06 Arena) glowing slag strip & cooling crust shader.
// Transitions smoothly from molten orange casting channels to quenched/cooled dark basalt after M28.
// Blend state contract: OPAQUE.

struct FoundrySlagParams {
    view_projection: mat4x4f,
    eye_time: vec4f,          // xyz = eye pos, w = time_s
    cool_state: vec4f,        // x = cool_progress [0=molten, 1=cooled], y = flow_speed, z = heat_glow, w = crack_scale
    crust_color: vec4f,       // rgb = cooled dark iron crust
    molten_color: vec4f,      // rgb = hot orange/amber core tint
};

@group(0) @binding(0) var<uniform> params: FoundrySlagParams;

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

fn slag_hash(p: vec2f) -> f32 {
    let q = fract(p * vec2f(234.17, 619.83));
    let r = q + dot(q, q + 37.91);
    return fract(r.x * r.y);
}

fn slag_noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = slag_hash(i);
    let b = slag_hash(i + vec2f(1.0, 0.0));
    let c = slag_hash(i + vec2f(0.0, 1.0));
    let d = slag_hash(i + vec2f(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

@vertex
fn foundry_slag_vertex(in: VertexInput) -> VertexOutput {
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
fn foundry_slag_fragment(in: VertexOutput) -> @location(0) vec4f {
    let cool = clamp(params.cool_state.x, 0.0, 1.0);
    // Monotonic phase: caller supplies pre-integrated phase in cool_state.y * time_s without rewind jumps.
    let t = params.eye_time.w * max(params.cool_state.y, 0.0);
    let scale = max(params.cool_state.w, 1.0);

    let flow_uv = vec2f(in.uv.x * scale, in.uv.y * (scale * 1.8) - t * 0.22);
    let n1 = slag_noise(flow_uv);
    let n2 = slag_noise(flow_uv * 2.3 + vec2f(n1 * 1.4, -t * 0.10));
    let vein = abs(n1 * 0.6 + n2 * 0.4 - 0.5) * 2.0;

    // Hot channel core fades toward edges and closes into thin cracks as cool_progress rises.
    let edge_heat = smoothstep(0.0, 0.25, in.uv.x) * smoothstep(1.0, 0.75, in.uv.x);
    let crack_width = mix(0.68, 0.10, cool);
    let molten_mask = clamp((1.0 - smoothstep(0.0, crack_width, vein)) * (0.45 + 0.55 * edge_heat), 0.0, 1.0);
    let pulse = 0.88 + 0.12 * sin(params.eye_time.w * 2.8 + in.world_pos.z * 1.1);

    // Subtle Lambertian lighting on the cooled basalt crust so cool -> 1.0 retains relief.
    let ndl = max(dot(in.world_normal, safe_normalize(vec3f(0.35, 0.85, 0.38), vec3f(0.0, 1.0, 0.0))), 0.0);
    let lit_crust = params.crust_color.rgb * (0.42 + 0.58 * ndl);

    let hot_core = mix(params.molten_color.rgb, vec3f(1.0, 0.92, 0.52), pow(max(molten_mask, 1e-5), 2.2));
    let glow = hot_core * params.cool_state.z * pulse * (1.0 - cool * 0.78);
    let rgb = mix(lit_crust, glow, molten_mask);
    return vec4f(rgb, 1.0);
}
