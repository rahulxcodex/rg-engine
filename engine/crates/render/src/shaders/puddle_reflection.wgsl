// District H (H1 Convoy Gate, H2 Paper Press, H3 Industrial Lane) wet puddle reflection decal shader.
// Renders Fresnel grazing reflections of overhead sodium/truck lamps with subtle wind ripples.
// Blend state contract: ALPHA BLEND — pipeline MUST use (SrcAlpha, OneMinusSrcAlpha).

struct PuddleParams {
    view_projection: mat4x4f,
    eye_time: vec4f,          // xyz = eye pos, w = time_s
    lamp_dir: vec4f,          // xyz = dominant overhead lamp direction, w = lamp_intensity
    lamp_color: vec4f,        // rgb = sodium amber or truck headlamp color, a = wetness [0..1]
    sky_color: vec4f,         // rgb = overcast sky reflection tint, a = ripple_strength
    puddle_tint: vec4f,       // rgb = dark wet asphalt base tint, a = edge_feather
};

@group(0) @binding(0) var<uniform> params: PuddleParams;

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

fn ripple_grad(xz: vec2f, t: f32) -> vec2f {
    let p1 = xz.x * 5.2 + t * 2.1;
    let p2 = xz.y * 6.7 - t * 1.7;
    let rel = xz - vec2f(0.35, -0.25);
    let r = length(rel);
    let r_dir = select(vec2f(0.0, 0.0), rel / r, r > 1e-4);
    let radial_slope = cos(r * 11.0 - t * 3.4) * 0.022;
    let dx = cos(p1) * 0.032 + radial_slope * r_dir.x;
    let dz = -sin(p2) * 0.028 + radial_slope * r_dir.y;
    return vec2f(dx, dz);
}

@vertex
fn puddle_vertex(in: VertexInput) -> VertexOutput {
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
fn puddle_fragment(in: VertexOutput) -> @location(0) vec4f {
    let centered = in.uv * 2.0 - vec2f(1.0, 1.0);
    let dist = length(centered * vec2f(1.0, 1.18));
    let ang = select(0.0, atan2(centered.y, centered.x), dist > 1e-4);
    let lobe = sin(ang * 3.0 + 0.9) * 0.14 + cos(ang * 5.0 - 0.5) * 0.06;
    let feather = clamp(params.puddle_tint.a, 0.08, 0.45);
    let e1 = 0.88 + lobe;
    let e0 = min(0.76 - feather + lobe, e1 - 0.04);
    let mask = 1.0 - smoothstep(e0, e1, dist);
    if mask < 0.01 {
        discard;
    }

    let g = ripple_grad(in.world_pos.xz, params.eye_time.w) * params.sky_color.a;
    let n = safe_normalize(in.world_normal + vec3f(-g.x, 0.0, -g.y), vec3f(0.0, 1.0, 0.0));
    let v = safe_normalize(params.eye_time.xyz - in.world_pos, vec3f(0.0, 1.0, 0.0));
    let l = safe_normalize(-params.lamp_dir.xyz, vec3f(0.0, 1.0, 0.0));
    let h = safe_normalize(l + v, n);

    let ndv = clamp(dot(n, v), 0.0, 1.0);
    let fresnel = 0.04 + 0.96 * pow(max(1.0 - ndv, 1e-4), 4.5);
    let ndh = max(dot(n, h), 1e-4);
    let spec_sharp = pow(ndh, 96.0) * params.lamp_dir.w;
    let spec_broad = pow(ndh, 18.0) * params.lamp_dir.w * 0.35;

    let reflection = mix(params.puddle_tint.rgb, params.sky_color.rgb, clamp(fresnel * 1.1, 0.0, 1.0))
                   + params.lamp_color.rgb * (spec_sharp + spec_broad);
    let alpha = clamp(mask * params.lamp_color.a * (0.48 + fresnel * 0.44), 0.0, 0.92);
    return vec4f(reflection, alpha);
}
