// District L (Reed Port) connected tide water, exposed mud shelf & reed-channel wake shader.
// Modes:
//   0 = Connected reed-channel water surface (tide datum + Fresnel sky reflection + shoreline foam)
//   1 = Wader bubble trail & subtle disturbance rings under pontoon throat
//   2 = Exposed low-tide mud sheen (M11/M12 tide_level <= -1.2 m)

struct TideWaterParams {
    view_projection: mat4x4f,
    eye_time: vec4f,         // xyz = eye pos, w = time_s
    shallow_color: vec4f,    // rgb = silty reed shallows, a = opacity
    deep_color: vec4f,       // rgb = deep channel slate-teal, a = foam_strength
    tide_state: vec4f,       // x = mode (0,1,2), y = tide_level_m, z = wave_amp, w = wind_speed
};

@group(0) @binding(0) var<uniform> params: TideWaterParams;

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
fn tide_water_vertex(in: VertexInput) -> VertexOutput {
    let model = mat4x4f(in.model_0, in.model_1, in.model_2, in.model_3);
    var pos = in.position;
    let t = params.eye_time.w;
    let mode = u32(round(clamp(params.tide_state.x, 0.0, 2.0)));
    if mode == 0u {
        let amp = max(params.tide_state.z, 0.0);
        let wind = clamp(0.6 + params.tide_state.w * 0.25, 0.4, 2.5);
        pos.y += sin(pos.x * 0.42 + t * 1.35 * wind) * cos(pos.z * 0.36 - t * 1.1 * wind) * amp;
        pos.y += params.tide_state.y;
    }
    let world = (model * vec4f(pos, 1.0)).xyz;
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
fn tide_water_fragment(in: VertexOutput) -> @location(0) vec4f {
    let mode = u32(round(clamp(params.tide_state.x, 0.0, 2.0)));
    let t = params.eye_time.w;
    let wind = clamp(0.6 + params.tide_state.w * 0.25, 0.4, 2.5);
    let n = safe_normalize(in.world_normal, vec3f(0.0, 1.0, 0.0));
    let v = safe_normalize(params.eye_time.xyz - in.world_pos, vec3f(0.0, 1.0, 0.0));
    let ndotv = clamp(dot(n, v), 0.0, 1.0);
    let fresnel = pow(max(1.0 - ndotv, 1e-4), 4.0);

    if mode == 1u {
        // Wader bubble rings along channel
        let p = in.uv * 2.0 - vec2f(1.0, 1.0);
        let d = length(p);
        let ring = (1.0 - smoothstep(0.0, 0.08, abs(fract(d * 2.0 - t * 0.9) - 0.5))) * (1.0 - smoothstep(0.45, 0.95, d));
        return vec4f(vec3f(0.84, 0.94, 0.97), clamp(ring * 0.85, 0.0, 1.0));
    }
    if mode == 2u {
        // Exposed low-tide mud bank sheen
        let grain = sin(in.world_pos.x * 1.9 + sin(in.world_pos.z * 1.4)) * 0.5 + 0.5;
        let mud = mix(vec3f(0.14, 0.12, 0.09), vec3f(0.24, 0.21, 0.16), grain);
        let spec = mix(0.04, 0.35, fresnel);
        return vec4f(mud + vec3f(0.32, 0.36, 0.38) * spec, 1.0);
    }

    // Mode 0: Connected water surface
    let ripple = sin(in.world_pos.x * 1.15 + t * 1.8 * wind) * cos(in.world_pos.z * 0.95 - t * 1.4 * wind) * 0.5 + 0.5;
    let depth_t = smoothstep(-1.5, 0.5, params.tide_state.y);
    let water = mix(params.shallow_color.rgb, params.deep_color.rgb, depth_t * 0.72 + ripple * 0.28);
    let foam = smoothstep(0.84, 0.96, ripple) * params.deep_color.a;
    let sky = vec3f(0.58, 0.66, 0.72);
    let rgb = mix(water, sky, fresnel * 0.58) + vec3f(0.88, 0.92, 0.94) * foam;
    return vec4f(rgb, clamp(params.shallow_color.a, 0.25, 0.96));
}
