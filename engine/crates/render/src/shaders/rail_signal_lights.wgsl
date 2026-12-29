// District K (Rail End) reversing lights, dispatch point lamps & M04/M33 blackout lanterns shader.
// Modes:
//   0 = Twin reversing rail-yard warning beacons (alternating amber/red, crouches stay visible)
//   1 = Dispatch perch switch-point indicator lamp (green clear / red mismatched warning)
//   2 = M33 blackout lantern guide pool

struct RailSignalParams {
    view_projection: mat4x4f,
    eye_time: vec4f,       // xyz = eye pos, w = time_s
    color_on: vec4f,       // rgb = active color, a = gain
    color_off: vec4f,      // rgb = unlit/secondary color, a = flash_hz
    state: vec4f,          // x = mode (0,1,2), y = mismatch_flag, z = blackout_factor, w = lamp_index
};

@group(0) @binding(0) var<uniform> params: RailSignalParams;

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
};

@vertex
fn rail_signal_vertex(in: VertexInput) -> VertexOutput {
    let model = mat4x4f(in.model_0, in.model_1, in.model_2, in.model_3);
    let world = (model * vec4f(in.position, 1.0)).xyz;
    var out: VertexOutput;
    out.clip_pos = params.view_projection * vec4f(world, 1.0);
    out.uv = in.uv;
    out.world_pos = world;
    return out;
}

@fragment
fn rail_signal_fragment(in: VertexOutput) -> @location(0) vec4f {
    let mode = u32(round(clamp(params.state.x, 0.0, 2.0)));
    let t = params.eye_time.w;
    let hz = max(params.color_off.a, 0.5);
    let radial = 1.0 - smoothstep(0.15, 0.92, length(in.uv * 2.0 - vec2f(1.0, 1.0)));

    if mode == 0u {
        let phase = fract(t * hz + params.state.w * 0.5);
        let pulse = smoothstep(0.05, 0.20, phase) * (1.0 - smoothstep(0.45, 0.65, phase));
        let col = mix(params.color_off.rgb * 0.22, params.color_on.rgb, pulse);
        return vec4f(col * params.color_on.a * (0.35 + 0.65 * radial), 1.0);
    }
    if mode == 1u {
        let mismatch = clamp(params.state.y, 0.0, 1.0);
        let blink = mix(1.0, step(0.5, fract(t * hz * 1.5)), mismatch);
        let col = mix(params.color_on.rgb, vec3f(1.0, 0.16, 0.12), mismatch);
        return vec4f(col * params.color_on.a * blink * (0.4 + 0.6 * radial), 1.0);
    }

    // Mode 2: M33 blackout lantern guide pool
    let warmth = 0.85 + 0.15 * sin(t * 7.2 + in.world_pos.x * 1.7);
    let alpha = clamp(radial * params.state.z * 0.88, 0.0, 1.0);
    return vec4f(params.color_on.rgb * params.color_on.a * warmth, alpha);
}
