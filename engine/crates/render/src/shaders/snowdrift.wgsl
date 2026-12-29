// Snowdrift accumulation shader for District A3/A4 high-elevation surfaces.
// Iteration 2: inverse-scale normal basis, normalized wind direction, smooth vertex lift, distance-dampened sparkle.

struct SnowParams {
    view_projection: mat4x4f,
    eye_time: vec4f,          // xyz = eye pos, w = time_s
    sun_direction: vec4f,
    sun_color: vec4f,
    ambient_color: vec4f,
    drift_params: vec4f,      // x = accumulation [0..1], y = slope_start, z = slope_end, w = sparkle_strength
    wind_params: vec4f,       // xy = wind dir, z = ripple_scale, w = melt_amount
    snow_albedo: vec4f,
};

@group(0) @binding(0) var<uniform> snow: SnowParams;
@group(1) @binding(0) var base_albedo_map: texture_2d<f32>;
@group(1) @binding(1) var melt_mask_map: texture_2d<f32>;
@group(1) @binding(2) var surface_sampler: sampler;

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

fn hash21(p: vec2f) -> f32 {
    let q = fract(p * vec2f(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

@vertex
fn snow_vertex(in: VertexInput) -> VertexOutput {
    let model = mat4x4f(in.model_0, in.model_1, in.model_2, in.model_3);
    // Correct normal transform for non-uniform scale (matches world.wgsl)
    let a = in.model_0.xyz;
    let b = in.model_1.xyz;
    let c = in.model_2.xyz;
    let normal_mat = mat3x3f(a / max(dot(a, a), 1e-6), b / max(dot(b, b), 1e-6), c / max(dot(c, c), 1e-6));
    let world_n = normalize(normal_mat * in.normal);

    let up_factor = smoothstep(snow.drift_params.y, snow.drift_params.z, world_n.y);
    // Lift along +Y only so hard-edged flat roofs do not split along corner normals
    let lift = clamp(up_factor * snow.drift_params.x * (1.0 - snow.wind_params.w) * 0.08, 0.0, 0.12);
    let world = (model * vec4f(in.position, 1.0)).xyz + vec3f(0.0, lift, 0.0);

    var out: VertexOutput;
    out.clip_pos = snow.view_projection * vec4f(world, 1.0);
    out.uv = in.uv;
    out.world_pos = world;
    out.world_normal = world_n;
    return out;
}

@fragment
fn snow_fragment(in: VertexOutput) -> @location(0) vec4f {
    let base_col = textureSample(base_albedo_map, surface_sampler, in.uv);
    let melt = textureSample(melt_mask_map, surface_sampler, in.uv).r;
    let up = smoothstep(snow.drift_params.y, snow.drift_params.z, in.world_normal.y);
    let cover = clamp(up * snow.drift_params.x * (1.0 - clamp(melt + snow.wind_params.w, 0.0, 1.0)), 0.0, 1.0);

    // Normalized wind-swept sastrugi ripples
    let wind_dir = normalize(snow.wind_params.xy + vec2f(1e-5, 0.0));
    let wind_coord = dot(in.world_pos.xz, wind_dir) * snow.wind_params.z;
    let ripple = sin(wind_coord + sin(in.world_pos.x * 0.45) * 1.3) * 0.07;
    let n = normalize(in.world_normal + vec3f(wind_dir.x * ripple, 0.0, wind_dir.y * ripple));

    let l = normalize(-snow.sun_direction.xyz);
    let view_vec = snow.eye_time.xyz - in.world_pos;
    let dist = length(view_vec);
    let v = view_vec / max(dist, 1e-4);
    let h = normalize(l + v);
    let ndl = max(dot(n, l), 0.0);
    let spec = pow(max(dot(n, h), 0.0), 48.0) * 0.18;

    // Distance-dampened glint prevents aliasing shimmer in motion
    let glint_fade = 1.0 - smoothstep(12.0, 48.0, dist);
    let glint = step(0.992, hash21(floor(in.world_pos.xz * 18.0))) * snow.drift_params.w * ndl * glint_fade;

    let snow_lit = snow.snow_albedo.rgb * (snow.ambient_color.rgb * 1.05 + snow.sun_color.rgb * ndl)
                 + snow.sun_color.rgb * (spec + glint);
    let final_rgb = mix(base_col.rgb * (snow.ambient_color.rgb + snow.sun_color.rgb * ndl), snow_lit, cover);
    return vec4f(final_rgb, base_col.a);
}
