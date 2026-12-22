struct PointLight {
    position_range: vec4f,
    intensity: vec4f,
};

struct Frame {
    view_projection: mat4x4f,
    shadow_projection: array<mat4x4f, 2>,
    eye: vec4f,
    sun_direction: vec4f,
    sun_intensity: vec4f,
    ambient: vec4f,
    forward: vec4f,
    lighting_params: vec4f,
    shadow_params: vec4f,
    points: array<PointLight, 64>,
};

struct Material {
    base: vec4f,
    emissive: vec4f,
    surface: vec4f, // roughness, metallic, cutoff, has normal map
};

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
@group(0) @binding(3) var<storage, read> clustered_lights: array<u32>;
@group(1) @binding(0) var<uniform> material: Material;
@group(1) @binding(1) var base_map: texture_2d<f32>;
@group(1) @binding(2) var normal_map: texture_2d<f32>;
@group(1) @binding(3) var material_sampler: sampler;

struct Input {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) tangent: vec4f,
    @location(4) model_0: vec4f,
    @location(5) model_1: vec4f,
    @location(6) model_2: vec4f,
    @location(7) model_3: vec4f,
    @location(8) lights: vec4u,
};

struct Varying {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) world: vec3f,
    @location(2) normal: vec3f,
    @location(3) tangent: vec4f,
    @location(4) @interpolate(flat) lights: vec4u,
};

@vertex
fn world_vertex(input: Input) -> Varying {
    let model = mat4x4f(input.model_0, input.model_1, input.model_2, input.model_3);
    let world = model * vec4f(input.position, 1.0);
    let a = input.model_0.xyz;
    let b = input.model_1.xyz;
    let c = input.model_2.xyz;
    let basis = mat3x3f(a / dot(a, a), b / dot(b, b), c / dot(c, c));
    var output: Varying;
    output.position = frame.view_projection * world;
    output.world = world.xyz;
    output.uv = input.uv;
    output.normal = normalize(basis * input.normal);
    output.tangent = vec4f(normalize((model * vec4f(input.tangent.xyz, 0.0)).xyz), input.tangent.w);
    output.lights = input.lights;
    return output;
}

struct ShadowVarying {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn shadow_vertex(input: Input) -> ShadowVarying {
    let model = mat4x4f(input.model_0, input.model_1, input.model_2, input.model_3);
    var output: ShadowVarying;
    output.position = frame.shadow_projection[u32(frame.shadow_params.w)] * model * vec4f(input.position, 1.0);
    output.uv = input.uv;
    return output;
}

@fragment
fn shadow_opaque(_input: ShadowVarying) {}

@fragment
fn shadow_fragment(input: ShadowVarying) {
    let alpha = textureSample(base_map, material_sampler, input.uv).a * material.base.a;
    if alpha < material.surface.z { discard; }
}

fn try_normalize(v: vec3f, fallback: vec3f) -> vec3f {
    let len_sq = dot(v, v);
    if len_sq > 1e-10 {
        return v * inverseSqrt(len_sq);
    }
    return fallback;
}

const VOGEL_16: array<vec2f, 16> = array<vec2f, 16>(
    vec2f(0.1767, 0.0),
    vec2f(-0.2256, 0.2072),
    vec2f(0.0268, -0.3944),
    vec2f(0.2896, 0.3652),
    vec2f(-0.5204, -0.1095),
    vec2f(0.4931, -0.3304),
    vec2f(-0.1892, 0.6194),
    vec2f(-0.2846, -0.6251),
    vec2f(0.6849, 0.2855),
    vec2f(-0.7429, 0.2141),
    vec2f(0.3989, -0.6969),
    vec2f(0.1811, 0.8165),
    vec2f(-0.6915, -0.5482),
    vec2f(0.8963, -0.0443),
    vec2f(-0.5621, 0.7667),
    vec2f(-0.0884, -0.9794),
);

fn sample_shadow_cascade(world: vec3f, normal: vec3f, light: vec3f, cascade: u32) -> f32 {
    let nl = max(0.0, dot(normal, light));
    // Normal-offset bias reduces shadow acne on curved/sloped geometry without peter-panning.
    let cascade_scale = select(1.0, 2.2, cascade == 1u);
    let offset_world = world + normal * (0.012 * cascade_scale * (1.0 - nl) + 0.004 * cascade_scale);
    let p = frame.shadow_projection[cascade] * vec4f(offset_world, 1.0);
    let uv = vec2f(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || p.z < 0.0 || p.z > 1.0 {
        return -1.0;
    }
    let texel = 1.0 / vec2f(textureDimensions(shadow_map));
    let biased = p.z - (0.00025 + 0.0006 * (1.0 - nl)) / cascade_scale;
    var visibility = 0.0;
    if frame.shadow_params.z > 1.5 {
        let radius = 1.75 * texel;
        for (var i = 0u; i < 16u; i += 1u) {
            visibility += textureSampleCompareLevel(
                shadow_map,
                shadow_sampler,
                uv + VOGEL_16[i] * radius,
                i32(cascade),
                biased
            );
        }
        return visibility / 16.0;
    }
    for (var y = -1; y <= 1; y += 1) {
        for (var x = -1; x <= 1; x += 1) {
            visibility += textureSampleCompareLevel(
                shadow_map,
                shadow_sampler,
                uv + texel * vec2f(f32(x), f32(y)),
                i32(cascade),
                biased
            );
        }
    }
    return visibility / 9.0;
}

fn shadow_visibility(world: vec3f, normal: vec3f, light: vec3f) -> f32 {
    let depth = dot(world - frame.eye.xyz, frame.forward.xyz);
    let max_range = frame.shadow_params.y;
    if depth > max_range { return 1.0; }
    let fade = 1.0 - smoothstep(max_range * 0.85, max_range, depth);
    if frame.shadow_params.z < 1.5 {
        let s0 = sample_shadow_cascade(world, normal, light, 0u);
        return mix(1.0, select(1.0, s0, s0 >= 0.0), fade);
    }
    var raw = 1.0;
    if depth < 0.82 * frame.shadow_params.x {
        let s0 = sample_shadow_cascade(world, normal, light, 0u);
        if s0 >= 0.0 {
            raw = s0;
        } else {
            // Wide FOV / aspect corners outside cascade 0 fall back seamlessly to cascade 1.
            let s1 = sample_shadow_cascade(world, normal, light, 1u);
            raw = select(1.0, s1, s1 >= 0.0);
        }
    } else if depth >= frame.shadow_params.x {
        let s1 = sample_shadow_cascade(world, normal, light, 1u);
        raw = select(1.0, s1, s1 >= 0.0);
    } else {
        let s0 = sample_shadow_cascade(world, normal, light, 0u);
        let s1 = sample_shadow_cascade(world, normal, light, 1u);
        let far_val = select(1.0, s1, s1 >= 0.0);
        let near_val = select(far_val, s0, s0 >= 0.0);
        raw = mix(near_val, far_val, smoothstep(0.82 * frame.shadow_params.x, frame.shadow_params.x, depth));
    }
    return mix(1.0, raw, fade);
}

const PI: f32 = 3.14159265359;

fn fresnel_schlick(f0: vec3f, vh: f32) -> vec3f {
    let s = clamp(1.0 - vh, 0.0, 1.0);
    let s2 = s * s;
    return f0 + (1.0 - f0) * (s2 * s2 * s);
}

fn fresnel_schlick_roughness(f0: vec3f, nv: f32, rough: f32) -> vec3f {
    let s = clamp(1.0 - nv, 0.0, 1.0);
    let s2 = s * s;
    return f0 + (max(vec3f(1.0 - rough), f0) - f0) * (s2 * s2 * s);
}

fn env_brdf_approx(rough: f32, nv: f32) -> vec2f {
    // Karis / Lazarov analytical split-sum BRDF approximation.
    let c0 = vec4f(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4f(1.0, 0.0425, 1.04, -0.04);
    let r = rough * c0 + c1;
    let a004 = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    return vec2f(-1.04, 1.04) * a004 + r.zw;
}

fn sample_hemi_env(dir: vec3f, base_ambient: vec3f, sun_dir: vec3f, sun_col: vec3f, rough: f32) -> vec3f {
    let up = clamp(dir.y * 0.5 + 0.5, 0.0, 1.0);
    let sky = base_ambient * vec3f(0.85, 1.02, 1.25) + sun_col * 0.04;
    let ground = base_ambient * vec3f(0.45, 0.42, 0.38);
    let hemi = mix(ground, sky, smoothstep(0.0, 1.0, up));
    let sun_lobe = pow(max(dot(dir, sun_dir), 0.0), mix(48.0, 2.0, rough)) * sun_col * 0.18 * (1.0 - rough * 0.7);
    return hemi + sun_lobe;
}

fn evaluate_light(n: vec3f, v: vec3f, l: vec3f, color: vec3f, metal: f32, rough: f32) -> vec3f {
    let h = try_normalize(v + l, n);
    let nv = max(dot(n, v), 0.0001);
    let nl = max(dot(n, l), 0.0);
    if nl <= 0.0 { return vec3f(0.0); }
    let nh = max(dot(n, h), 0.0);
    let vh = clamp(dot(v, h), 0.0, 1.0);
    let alpha = rough * rough;
    let a2 = max(alpha * alpha, 1e-6);
    // Numerically stable GGX NDF without crushing smooth specular peaks.
    let d_term = nh * nh * (a2 - 1.0) + 1.0;
    let distribution = a2 / max(PI * d_term * d_term, 1e-9);
    let g_v = nl * sqrt(a2 + (1.0 - a2) * nv * nv);
    let g_l = nv * sqrt(a2 + (1.0 - a2) * nl * nl);
    let vis = 0.5 / max(g_v + g_l, 1e-5);
    let f0 = mix(vec3f(0.04), color, metal);
    let fresnel = fresnel_schlick(f0, vh);
    // Fdez-Aguera multiscattering energy compensation for rough metals/dielectrics.
    let ab = env_brdf_approx(rough, nv);
    let energy_loss = 1.0 - clamp(ab.x + ab.y, 0.0, 1.0);
    let multi_scatter = vec3f(1.0) + f0 * (energy_loss / max(1.0 - energy_loss, 0.25)) * 0.45;
    let spec = min(distribution * vis, 64.0) * fresnel * multi_scatter;
    let diffuse = (vec3f(1.0) - fresnel) * (1.0 - metal) * color / PI;
    return (diffuse + spec) * nl;
}

fn shade_surface(input: Varying, base: vec4f) -> vec4f {
    let n = try_normalize(input.normal, vec3f(0.0, 1.0, 0.0));
    var normal = n;
    if material.surface.w > 0.5 {
        let map_normal = textureSample(normal_map, material_sampler, input.uv).xyz * 2.0 - 1.0;
        let t_ortho = input.tangent.xyz - n * dot(n, input.tangent.xyz);
        let fallback_t = select(vec3f(0.0, 0.0, 1.0), vec3f(1.0, 0.0, 0.0), abs(n.x) < 0.9);
        let t = try_normalize(t_ortho, try_normalize(cross(fallback_t, n), vec3f(1.0, 0.0, 0.0)));
        let b = cross(n, t) * input.tangent.w;
        normal = try_normalize(mat3x3f(t, b, n) * map_normal, n);
    }
    let v = try_normalize(frame.eye.xyz - input.world, vec3f(0.0, 0.0, 1.0));
    let nv = max(dot(normal, v), 0.0001);
    let direction = frame.sun_direction.xyz;
    let roughness = clamp(material.surface.x, 0.045, 1.0);
    let metallic = clamp(material.surface.y, 0.0, 1.0);

    let f0 = mix(vec3f(0.04), base.rgb, metallic);
    let f_env = fresnel_schlick_roughness(f0, nv, roughness);
    let ab = env_brdf_approx(roughness, nv);
    let k_d = (vec3f(1.0) - f_env) * (1.0 - metallic);
    let irradiance = sample_hemi_env(normal, frame.ambient.xyz, direction, frame.sun_intensity.xyz, 1.0);
    let refl_dir = reflect(-v, normal);
    let prefiltered = sample_hemi_env(refl_dir, frame.ambient.xyz, direction, frame.sun_intensity.xyz, roughness);
    let diffuse_ambient = k_d * base.rgb * irradiance;
    let specular_ambient = prefiltered * (f_env * ab.x + ab.y);

    var radiance_diff = diffuse_ambient + material.emissive.xyz;
    var radiance_spec = specular_ambient;
    let sun_vis = shadow_visibility(input.world, normal, direction);
    let sun_full = evaluate_light(normal, v, direction, base.rgb, metallic, roughness)
        * frame.sun_intensity.xyz * sun_vis;
    // Separate rough diffuse vs crisp Fresnel reflection contribution for transparent glass.
    let sun_fresnel = fresnel_schlick(f0, clamp(dot(v, try_normalize(v + direction, normal)), 0.0, 1.0));
    let sun_diff_share = (vec3f(1.0) - sun_fresnel) * (1.0 - metallic);
    radiance_diff += sun_full * sun_diff_share;
    radiance_spec += sun_full * (vec3f(1.0) - sun_diff_share);

    var indices = array<u32, 8>(input.lights.x, input.lights.y, input.lights.z, input.lights.w,
        0xffffffffu, 0xffffffffu, 0xffffffffu, 0xffffffffu);
    if frame.ambient.w > 0.5 {
        let tile = min(vec2u(input.position.xy / frame.lighting_params.xy * vec2f(12.0, 8.0)), vec2u(11, 7));
        let depth = max(dot(input.world - frame.eye.xyz, frame.forward.xyz), frame.lighting_params.z);
        let slice = min(u32(log(depth / frame.lighting_params.z) / log(frame.lighting_params.w / frame.lighting_params.z) * 12.0), 11u);
        let offset = ((slice * 8u + tile.y) * 12u + tile.x) * 8u;
        for (var i = 0u; i < 8u; i += 1u) { indices[i] = clustered_lights[offset + i]; }
    }
    for (var i = 0u; i < 8u; i += 1u) {
        let index = indices[i];
        if index >= 64u { continue; }
        let light = frame.points[index];
        let offset = light.position_range.xyz - input.world;
        let distance2 = dot(offset, offset);
        let ratio = distance2 / (light.position_range.w * light.position_range.w);
        let cutoff = max(1.0 - ratio * ratio, 0.0);
        let attenuation = cutoff * cutoff / max(distance2, 0.05);
        let l = offset * inverseSqrt(max(distance2, 0.000001));
        let p_contrib = evaluate_light(normal, v, l, base.rgb, metallic, roughness) * light.intensity.xyz * attenuation;
        radiance_diff += p_contrib * (1.0 - metallic);
        radiance_spec += p_contrib * metallic;
    }
    if material.emissive.w > 0.5 {
        let alpha = clamp(base.a, 0.0, 1.0);
        // Physical premultiplied glass: diffuse scales by alpha while Fresnel reflection persists.
        let out_alpha = clamp(alpha + max(f_env.r, max(f_env.g, f_env.b)) * (1.0 - alpha), 0.0, 1.0);
        return vec4f(radiance_diff * alpha + radiance_spec * (0.4 + 0.6 * alpha), out_alpha);
    }
    return vec4f(radiance_diff + radiance_spec, 1.0);
}

@fragment
fn world_opaque(input: Varying) -> @location(0) vec4f {
    let base = textureSample(base_map, material_sampler, input.uv) * material.base;
    return shade_surface(input, base);
}

@fragment
fn world_fragment(input: Varying) -> @location(0) vec4f {
    let base = textureSample(base_map, material_sampler, input.uv) * material.base;
    if base.a < material.surface.z { discard; }
    return shade_surface(input, base);
}
