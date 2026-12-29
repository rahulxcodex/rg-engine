// Interactive bending grass shader (Interactive_Grass_Field / WalkerFoot_Collider)
// Matches rg-engine WGSL conventions (mat4x4f / vec4f / texture_2d<f32>).
// Iteration 2: yaw-rotated normals, stiffness damping, foot velocity bias, clamped crush.

struct GrassParams {
    view_projection: mat4x4f,
    wind_dir_speed: vec4f,   // xy = normalized wind dir, z = wind speed, w = time_s
    bend_params: vec4f,      // x = default bend radius_m, y = max bend angle, z = stiffness [0.1..4.0], w = foot_count
    sun_direction: vec4f,
    sun_color: vec4f,
    ambient_color: vec4f,
    tip_color: vec4f,
    root_color: vec4f,
};

struct WalkerFoot {
    position_radius: vec4f,  // xyz = world foot pos, w = collider radius_m (0 = use default)
    velocity_weight: vec4f,  // xyz = velocity m/s, w = bend strength [0..1]
};

@group(0) @binding(0) var<uniform> params: GrassParams;
@group(0) @binding(1) var<storage, read> walker_feet: array<WalkerFoot>;

struct VertexInput {
    @location(0) position: vec3f,    // local blade position (y = 0 at root, 1 at tip)
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) instance_pos: vec4f, // xyz = world root, w = yaw radians
    @location(4) instance_misc: vec4f,// x = height_m, y = phase, z = width_m, w = color tint
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) normal: vec3f,
    @location(2) world_pos: vec3f,
    @location(3) tint: f32,
};

@vertex
fn grass_vertex(in: VertexInput) -> VertexOutput {
    let h = clamp(in.uv.y, 0.0, 1.0);
    let bend_curve = h * h;
    let stiffness = max(params.bend_params.z, 0.1);
    let compliance = 1.0 / stiffness;

    let cy = cos(in.instance_pos.w);
    let sy = sin(in.instance_pos.w);
    let scaled = vec3f(
        in.position.x * in.instance_misc.z,
        in.position.y * in.instance_misc.x,
        in.position.z * in.instance_misc.z,
    );
    var world = vec3f(
        scaled.x * cy - scaled.z * sy,
        scaled.y,
        scaled.x * sy + scaled.z * cy,
    ) + in.instance_pos.xyz;

    // Rotate local normal by instance yaw so lighting matches blade orientation
    let rot_normal = vec3f(
        in.normal.x * cy - in.normal.z * sy,
        in.normal.y,
        in.normal.x * sy + in.normal.z * cy,
    );

    // Ambient wind sway damped by stiffness
    let t = params.wind_dir_speed.w;
    let gust = sin(t * params.wind_dir_speed.z * 1.4 + dot(in.instance_pos.xz, vec2f(0.37, 0.53)) + in.instance_misc.y) * 0.5 + 0.5;
    let wind_dir = normalize(params.wind_dir_speed.xy + vec2f(1e-5, 0.0));
    let sway = wind_dir * (0.14 + 0.22 * gust) * params.wind_dir_speed.z * compliance * bend_curve;
    world.x += sway.x;
    world.z += sway.y;

    // WalkerFoot_Collider trample / deflection with velocity bias & strict clamping
    let foot_count = u32(params.bend_params.w);
    var total_deflect = vec2f(0.0, 0.0);
    var crush = 0.0;
    for (var i = 0u; i < foot_count; i = i + 1u) {
        let foot = walker_feet[i];
        let delta = world.xz - foot.position_radius.xz;
        let dist = length(delta);
        let radius = select(params.bend_params.x, foot.position_radius.w, foot.position_radius.w > 0.001);
        if dist < radius && dist > 1e-4 {
            let falloff = (1.0 - dist / radius) * clamp(foot.velocity_weight.w, 0.0, 1.0);
            let radial = delta / dist;
            let vel_xz = foot.velocity_weight.xz;
            let vel_len = length(vel_xz);
            let vel_dir = select(vec2f(0.0, 0.0), vel_xz / max(vel_len, 1e-4), vel_len > 0.05);
            let push_dir = normalize(radial + vel_dir * clamp(vel_len * 0.18, 0.0, 0.65) + vec2f(1e-5, 0.0));
            total_deflect += push_dir * falloff * params.bend_params.y * compliance;
            crush = max(crush, falloff * 0.55);
        }
    }
    let deflect_len = length(total_deflect);
    let max_deflect = in.instance_misc.x * 0.85;
    if deflect_len > max_deflect {
        total_deflect = total_deflect * (max_deflect / deflect_len);
    }
    crush = clamp(crush, 0.0, 0.65);

    world.x += total_deflect.x * bend_curve;
    world.z += total_deflect.y * bend_curve;
    world.y = max(in.instance_pos.y + 0.02 * h, world.y - crush * in.instance_misc.x * 0.45 * bend_curve);

    var out: VertexOutput;
    out.clip_pos = params.view_projection * vec4f(world, 1.0);
    out.uv = in.uv;
    out.world_pos = world;
    out.normal = normalize(vec3f(rot_normal.x + total_deflect.x * 0.5, max(0.35, rot_normal.y), rot_normal.z + total_deflect.y * 0.5));
    out.tint = in.instance_misc.w;
    return out;
}

@fragment
fn grass_fragment(in: VertexOutput) -> @location(0) vec4f {
    let h = clamp(in.uv.y, 0.0, 1.0);
    let albedo = mix(params.root_color.rgb, params.tip_color.rgb, pow(h, 0.85)) * mix(0.84, 1.16, in.tint);
    let n = normalize(in.normal);
    let l = normalize(-params.sun_direction.xyz);
    let ndl = max(dot(n, l), 0.0);
    // Soft backlit translucency at blade tips
    let sss = pow(max(dot(-n, l), 0.0), 2.0) * h * 0.35;
    let lit = albedo * (params.ambient_color.rgb * mix(0.55, 1.0, h) + params.sun_color.rgb * (ndl + sss));
    return vec4f(lit, 1.0);
}
