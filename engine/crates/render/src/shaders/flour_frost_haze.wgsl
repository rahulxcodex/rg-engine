// District I/J atmospheric flour haze (J1 Ration Row) & cold-store frost condensation (J3 / I3 S01) shader.
// Modes:
//   0 = Ration Hall drifting flour haze sheet (warm lit dust motes)
//   1 = Cold Store frosted doorway vapor & retreating ice-tray sheen

struct FlourFrostParams {
    view_projection: mat4x4f,
    eye_time: vec4f,      // xyz = eye pos, w = time_s
    tint_color: vec4f,    // rgb = warm flour or cool frost, a = density
    params_vec: vec4f,    // x = mode (0,1), y = drift_speed, z = frost_retreat [0..1], w = softness
};

@group(0) @binding(0) var<uniform> params: FlourFrostParams;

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
fn flour_frost_vertex(in: VertexInput) -> VertexOutput {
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
fn flour_frost_fragment(in: VertexOutput) -> @location(0) vec4f {
    let mode = u32(round(clamp(params.params_vec.x, 0.0, 1.0)));
    let t = params.eye_time.w * max(params.params_vec.y, 0.1);
    let v = safe_normalize(params.eye_time.xyz - in.world_pos, vec3f(0.0, 0.0, 1.0));
    let n = safe_normalize(in.world_normal, vec3f(0.0, 0.0, 1.0));
    let soft = clamp(params.params_vec.w, 0.08, 0.45);
    let facing = smoothstep(0.04, max(0.08, soft * 1.4), abs(dot(n, v)));

    let edge_x = smoothstep(0.0, soft, in.uv.x) * (1.0 - smoothstep(1.0 - soft, 1.0, in.uv.x));
    let edge_y = smoothstep(0.0, soft, in.uv.y) * (1.0 - smoothstep(1.0 - soft, 1.0, in.uv.y));
    let n1 = sin(in.uv.x * 7.5 + t * 0.8 + sin(in.uv.y * 5.2 - t * 0.5)) * 0.5 + 0.5;
    let n2 = cos(in.uv.y * 9.0 - t * 1.1 + in.uv.x * 3.4) * 0.5 + 0.5;
    let wisps = mix(n1, n2, 0.45);

    if mode == 1u {
        // Frost vapor retreating inward as S01 ice trays balance
        let retreat = clamp(params.params_vec.z, 0.0, 1.0);
        let dist = length(in.uv * 2.0 - vec2f(1.0, 1.0));
        let outer = max(0.28, 1.0 - retreat * 0.68);
        let inner = min(0.25, outer - 0.03);
        let ring = 1.0 - smoothstep(inner, outer, dist);
        let alpha = clamp(ring * wisps * params.tint_color.a * facing, 0.0, 1.0);
        return vec4f(params.tint_color.rgb, alpha);
    }

    // Mode 0: Flour haze drifting softly under J1 dull orange awnings
    let alpha = clamp(edge_x * edge_y * wisps * params.tint_color.a * facing, 0.0, 1.0);
    return vec4f(params.tint_color.rgb, alpha);
}
