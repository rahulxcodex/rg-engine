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
fn shadow_fragment(input: ShadowVarying) {
    let alpha = textureSample(base_map, material_sampler, input.uv).a * material.base.a;
    if alpha < material.surface.z { discard; }
}

fn pcf(world: vec3f, normal: vec3f, light: vec3f, cascade: u32) -> f32 {
    let p = frame.shadow_projection[cascade] * vec4f(world, 1.0);
    let uv = vec2f(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || p.z < 0.0 || p.z > 1.0 {
        return 1.0;
    }
    let texel = 1.0 / vec2f(textureDimensions(shadow_map));
    let biased = p.z - (0.0006 + 0.0014 * (1.0 - max(0.0, dot(normal, light))));
    var visibility = 0.0;
    for (var y = -1; y <= 1; y += 1) {
        for (var x = -1; x <= 1; x += 1) {
            visibility += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + texel * vec2f(f32(x), f32(y)), i32(cascade), biased);
        }
    }
    return visibility / 9.0;
}

fn shadow_visibility(world: vec3f, normal: vec3f, light: vec3f) -> f32 {
    let depth = dot(world - frame.eye.xyz, frame.forward.xyz);
    if depth > frame.shadow_params.y { return 1.0; }
    if frame.shadow_params.z < 1.5 || depth < 0.82 * frame.shadow_params.x {
        return pcf(world, normal, light, 0u);
    }
    let far = pcf(world, normal, light, 1u);
    if depth >= frame.shadow_params.x { return far; }
    return mix(pcf(world, normal, light, 0u), far, smoothstep(0.82 * frame.shadow_params.x, frame.shadow_params.x, depth));
}

const PI: f32 = 3.14159265359;

fn evaluate_light(n: vec3f, v: vec3f, l: vec3f, color: vec3f, metal: f32, rough: f32) -> vec3f {
    let h = (v + l) * inverseSqrt(max(dot(v + l, v + l), 0.000001));
    let nv = max(dot(n, v), 0.0001);
    let nl = max(dot(n, l), 0.0);
    let nh = max(dot(n, h), 0.0);
    let vh = clamp(dot(v, h), 0.0, 1.0);
    let a2 = rough * rough * rough * rough;
    let denominator = nh * nh * (a2 - 1.0) + 1.0;
    let distribution = a2 / max(PI * denominator * denominator, 0.000001);
    let smith = 0.5 / max(nl * sqrt(a2 + (1.0 - a2) * nv * nv) + nv * sqrt(a2 + (1.0 - a2) * nl * nl), 0.0001);
    let f0 = mix(vec3f(0.04), color, metal);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0);
    let diffuse = (1.0 - fresnel) * (1.0 - metal) * color / PI;
    return (diffuse + distribution * smith * fresnel) * nl;
}

@fragment
fn world_fragment(input: Varying) -> @location(0) vec4f {
    let base = textureSample(base_map, material_sampler, input.uv) * material.base;
    let map_normal = textureSample(normal_map, material_sampler, input.uv).xyz * 2.0 - 1.0;
    if base.a < material.surface.z { discard; }
    let n = normalize(input.normal);
    let raw_t = input.tangent.xyz - n * dot(n, input.tangent.xyz);
    let raw_t_len = length(raw_t);
    let fallback_t = select(normalize(cross(n, vec3f(0.0, 1.0, 0.0))), normalize(cross(n, vec3f(1.0, 0.0, 0.0))), abs(n.y) > 0.99);
    let t = select(fallback_t, raw_t / raw_t_len, raw_t_len > 1e-5);
    let b = cross(n, t) * input.tangent.w;
    let normal = normalize(mix(n, mat3x3f(t, b, n) * map_normal, material.surface.w));
    let v = normalize(frame.eye.xyz - input.world);
    let direction = frame.sun_direction.xyz;
    let roughness = max(material.surface.x, 0.045);
    let metallic = material.surface.y;
    let diffuse_ambient = base.rgb * (1.0 - metallic);
    let specular_ambient = mix(vec3f(0.04), base.rgb, metallic) * (1.0 - roughness * 0.75);
    var radiance = (diffuse_ambient + specular_ambient) * frame.ambient.xyz + material.emissive.xyz;
    radiance += evaluate_light(normal, v, direction, base.rgb, metallic, roughness)
        * frame.sun_intensity.xyz * shadow_visibility(input.world, normal, direction);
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
        radiance += evaluate_light(normal, v, l, base.rgb, metallic, roughness) * light.intensity.xyz * attenuation;
    }
    let alpha = select(1.0, base.a, material.emissive.w > 0.5);
    return vec4f(radiance * alpha, alpha);
}
