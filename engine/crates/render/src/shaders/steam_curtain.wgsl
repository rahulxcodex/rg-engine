// District F (F3 Public Baths) & District H (H3 / B06 Casting Floor) dynamic steam curtain shader.
// Modes:
//   0 = F3 bath steam curtain venting between waist-high green tile dividers (rises from floor)
//   1 = H3 / B06 overhead coolant curtain steam (falls from pinned overhead nozzle manifold)
// Blend state contract: PREMULTIPLIED ALPHA — pipeline MUST use (One, OneMinusSrcAlpha).

struct SteamCurtainParams {
    view_projection: mat4x4f,
    eye_time: vec4f,          // xyz = eye pos, w = time_s
    light_dir: vec4f,         // xyz = normalized sun/lamp dir, w = ambient_floor
    steam_color: vec4f,       // rgb = base tint, a = max_opacity
    vent_state: vec4f,        // x = vent_open [0..1], y = mode (0=bath, 1=coolant), z = curl_speed, w = height_m
};

@group(0) @binding(0) var<uniform> params: SteamCurtainParams;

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

fn hash21(p: vec2f) -> f32 {
    let q = fract(p * vec2f(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

fn value_noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2f(1.0, 0.0));
    let c = hash21(i + vec2f(0.0, 1.0));
    let d = hash21(i + vec2f(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm3(p: vec2f) -> f32 {
    var val = 0.0;
    var amp = 0.5;
    var freq = 1.0;
    for (var i = 0; i < 3; i = i + 1) {
        val += value_noise(p * freq) * amp;
        freq *= 2.05;
        amp *= 0.5;
    }
    return val;
}

@vertex
fn steam_curtain_vertex(in: VertexInput) -> VertexOutput {
    let model = mat4x4f(in.model_0, in.model_1, in.model_2, in.model_3);
    var world = (model * vec4f(in.position, 1.0)).xyz;
    let t = params.eye_time.w * max(params.vent_state.z, 0.2);
    let mode = u32(round(clamp(params.vent_state.y, 0.0, 1.0)));
    let span_scale = clamp(params.vent_state.w * 0.035, 0.03, 0.14);

    let a = in.model_0.xyz;
    let b = in.model_1.xyz;
    let c = in.model_2.xyz;
    let nmat = mat3x3f(a / max(dot(a, a), 1e-6), b / max(dot(b, b), 1e-6), c / max(dot(c, c), 1e-6));
    let world_n = safe_normalize(nmat * in.normal, vec3f(0.0, 0.0, 1.0));

    // Mode 1 (coolant curtain) pins top edge (uv.y == 1.0) to the overhead nozzle manifold.
    let free_span = select(in.uv.y, 1.0 - in.uv.y, mode == 1u);
    let sway = sin(in.uv.y * 4.5 - t * 1.6 + world.x * 0.7) * span_scale * free_span * sin(in.uv.x * 3.14159);
    world += world_n * sway;

    var out: VertexOutput;
    out.clip_pos = params.view_projection * vec4f(world, 1.0);
    out.uv = in.uv;
    out.world_pos = world;
    out.world_normal = world_n;
    return out;
}

@fragment
fn steam_curtain_fragment(in: VertexOutput) -> @location(0) vec4f {
    let t = params.eye_time.w * max(params.vent_state.z, 0.2);
    let mode = u32(round(clamp(params.vent_state.y, 0.0, 1.0)));
    let vent = clamp(params.vent_state.x, 0.0, 1.0);

    // Bath steam rises; coolant curtain falls from overhead nozzles.
    let flow_dir = select(1.0, -1.0, mode == 1u);
    let uv_a = vec2f(in.uv.x * 3.5 + sin(t * 0.4) * 0.12, in.uv.y * 2.8 - flow_dir * t * 0.55);
    let uv_b = vec2f(in.uv.x * 6.2 - t * 0.18, in.uv.y * 5.1 - flow_dir * t * 0.92);
    let plume = fbm3(uv_a) * 0.65 + fbm3(uv_b) * 0.35;

    // Soft side & top/bottom feather so curtain edges never hard-clip geometry.
    let edge_x = smoothstep(0.0, 0.16, in.uv.x) * smoothstep(1.0, 0.84, in.uv.x);
    let edge_y = smoothstep(0.0, 0.14, in.uv.y) * smoothstep(1.0, 0.82, in.uv.y);

    // Venting opens clear sightlines through the steam sheet.
    let density_cut = mix(0.22, 0.72, vent);
    let core = smoothstep(density_cut, density_cut + 0.38, plume) * edge_x * edge_y;

    let v = safe_normalize(params.eye_time.xyz - in.world_pos, vec3f(0.0, 0.0, 1.0));
    let l = safe_normalize(-params.light_dir.xyz, vec3f(0.0, 1.0, 0.0));
    let grazing_fade = smoothstep(0.05, 0.35, abs(dot(in.world_normal, v)));
    let back_scatter = pow(max(dot(-l, v), 0.0), 3.0) * 0.45;
    let ndl = abs(dot(in.world_normal, l)) * 0.45 + params.light_dir.w;

    let tint = select(params.steam_color.rgb, params.steam_color.rgb * vec3f(0.86, 0.96, 1.02), mode == 1u);
    let lit = tint * (ndl + back_scatter);
    let alpha = clamp(core * grazing_fade * params.steam_color.a * (1.0 - vent * 0.62), 0.0, 0.92);
    if alpha < 0.01 {
        discard;
    }
    return vec4f(lit * alpha, alpha);
}
