// District C, D & E water & sump band shader.
// Modes:
//   0 = Independent C3 pool drain plane (decoupled from 152 m Lake Vela datum)
//   1 = Lake Vela shoreline ripples
//   2 = Dam spillway mist/foam sheet (tangent-space vertical perturbation)
//   3 = E4 animated falling sump water bands exposing yellow footholds
// Iteration 2: analytic wave-derivative normals, tangent-space Mode 2 spillway flow,
//              layered multi-frequency Mode 3 downward falling water streaks.

struct WaterCdeParams {
    view_projection: mat4x4f,
    eye_time: vec4f,          // xyz = eye pos, w = time_s
    sun_direction: vec4f,
    sun_color: vec4f,
    shallow_color: vec4f,
    deep_color: vec4f,
    level_mode: vec4f,        // x = pool_level_m (independent of 152m lake), y = lake_datum_m, z = mode, w = foam_strength
};

@group(0) @binding(0) var<uniform> water: WaterCdeParams;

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
    @location(3) world_tangent: vec3f,
};

fn wave_height_and_grad(xz: vec2f, t: f32, freq: f32, amp: f32) -> vec3f {
    let p1 = xz.x * freq + t * 1.9;
    let p2 = xz.y * (freq * 1.17) - t * 1.4;
    let p3 = (xz.x * 0.7 - xz.y * 0.7) * (freq * 1.65) + t * 2.3;
    let h = (sin(p1) + cos(p2) + sin(p3) * 0.45) * amp;
    let dhdx = (cos(p1) * freq + cos(p3) * freq * 1.65 * 0.7 * 0.45) * amp;
    let dhdz = (-sin(p2) * freq * 1.17 - cos(p3) * freq * 1.65 * 0.7 * 0.45) * amp;
    return vec3f(h, dhdx, dhdz);
}

@vertex
fn water_cde_vertex(in: VertexInput) -> VertexOutput {
    let model = mat4x4f(in.model_0, in.model_1, in.model_2, in.model_3);
    var pos = (model * vec4f(in.position, 1.0)).xyz;
    let t = water.eye_time.w;
    let mode = u32(water.level_mode.z);

    let a = in.model_0.xyz;
    let b = in.model_1.xyz;
    let c = in.model_2.xyz;
    let nmat = mat3x3f(a / max(dot(a, a), 1e-6), b / max(dot(b, b), 1e-6), c / max(dot(c, c), 1e-6));
    let world_n = normalize(nmat * in.normal);
    let up_ref = select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(world_n.y) > 0.92);
    let world_t = normalize(cross(up_ref, world_n));

    if mode == 0u {
        let wg = wave_height_and_grad(pos.xz, t, 1.85, 0.015);
        pos.y = water.level_mode.x + wg.x;
    } else if mode == 1u {
        let wg = wave_height_and_grad(pos.xz, t, 0.72, 0.036);
        pos.y = water.level_mode.y + wg.x;
    }

    var out: VertexOutput;
    out.clip_pos = water.view_projection * vec4f(pos, 1.0);
    out.uv = in.uv;
    out.world_pos = pos;
    out.world_normal = world_n;
    out.world_tangent = world_t;
    return out;
}

@fragment
fn water_cde_fragment(in: VertexOutput) -> @location(0) vec4f {
    let t = water.eye_time.w;
    let mode = u32(water.level_mode.z);
    let l = normalize(-water.sun_direction.xyz);
    let v = normalize(water.eye_time.xyz - in.world_pos);
    let world_b = normalize(cross(in.world_normal, in.world_tangent));

    if mode == 3u {
        // E4 downward-falling sump water bands with multi-frequency breakup revealing yellow footholds
        let u = in.uv.x;
        let flow_v = in.uv.y + t * 0.42; // downward flow in glTF top-down UV
        let col_mask = smoothstep(0.28, 0.72, sin(u * 18.85 + sin(flow_v * 6.0) * 0.35) * 0.5 + 0.5);
        let streak_a = sin(flow_v * 14.0 + u * 9.0) * 0.5 + 0.5;
        let streak_b = sin(flow_v * 27.0 - u * 13.0) * 0.5 + 0.5;
        let gate = smoothstep(0.25, 0.78, sin(t * 1.1 + floor(u * 3.0) * 1.7) * 0.5 + 0.5);
        let flow = col_mask * (0.55 * streak_a + 0.45 * streak_b) * (1.0 - 0.58 * gate);
        let rgb = mix(water.deep_color.rgb, water.shallow_color.rgb, flow)
                * (0.68 + 0.32 * max(dot(in.world_normal, l), 0.0));
        return vec4f(rgb, clamp(flow * 0.82, 0.08, 0.88));
    }

    var n: vec3f;
    var foam_sig: f32;
    if mode == 2u {
        // Vertical dam spillway sheet perturbed in tangent space
        let flow_uv = vec2f(in.uv.x * 4.5, in.uv.y * 6.0 + t * 1.35);
        let s1 = cos(flow_uv.x * 6.283 + sin(flow_uv.y * 2.1)) * 0.09;
        let s2 = sin(flow_uv.y * 9.424 - flow_uv.x * 3.1) * 0.11;
        n = normalize(in.world_normal + in.world_tangent * s1 + world_b * s2);
        foam_sig = clamp(0.45 + 0.55 * (sin(flow_uv.y * 8.0) * 0.5 + 0.5), 0.0, 1.0);
    } else {
        let freq = select(0.95, 2.2, mode == 0u);
        let wg = wave_height_and_grad(in.world_pos.xz, t, freq, 0.05);
        n = normalize(in.world_normal + vec3f(-wg.y, 0.0, -wg.z));
        foam_sig = smoothstep(0.03, 0.08, length(wg.yz));
    }

    let fresnel = pow(1.0 - max(dot(n, v), 0.0), 4.0);
    let h = normalize(l + v);
    let spec = pow(max(dot(n, h), 0.0), 64.0) * 0.78;
    let edge_foam = foam_sig * water.level_mode.w;
    let base = mix(water.deep_color.rgb, water.shallow_color.rgb, clamp(fresnel * 1.15, 0.0, 1.0));
    let rgb = mix(base + water.sun_color.rgb * spec, vec3f(0.92, 0.96, 0.98), clamp(edge_foam, 0.0, 0.85));
    let alpha = select(0.72 + fresnel * 0.22, 0.42 + edge_foam * 0.45, mode == 2u);
    return vec4f(rgb, clamp(alpha, 0.15, 0.96));
}
