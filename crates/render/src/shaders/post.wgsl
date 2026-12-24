struct Post {
    inverse_view_projection: mat4x4f,
    eye: vec4f,
    settings: vec4f, // exposure, bloom, manual sRGB encode, smoke count
    lens: vec4f, // center in output pixels, radius, enabled
    output_size: vec4f,
    spheres: array<vec4f, 16>,
    densities: array<vec4f, 16>,
};

@group(0) @binding(0) var<uniform> post: Post;
@group(0) @binding(1) var scene_color: texture_2d<f32>;
@group(0) @binding(2) var scene_depth: texture_depth_2d;

@group(0) @binding(3) var linear_clamp: sampler;

struct Fullscreen {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn fullscreen(@builtin(vertex_index) i: u32) -> Fullscreen {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    var output: Fullscreen;
    output.position = vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    output.uv = uv;
    return output;
}

fn load(pixel: vec2i) -> vec3f {
    let extent = vec2i(textureDimensions(scene_color));
    return textureLoad(scene_color, clamp(pixel, vec2i(0), extent - 1), 0).rgb;
}

fn luminance(color: vec3f) -> f32 {
    return dot(color, vec3f(0.2126, 0.7152, 0.0722));
}

fn srgb(color: vec3f) -> vec3f {
    let safe = max(color, vec3f(1e-6));
    return select(1.055 * pow(safe, vec3f(1.0 / 2.4)) - 0.055,
        color * 12.92, color <= vec3f(0.0031308));
}

// Stephen Hill fitted ACES RRT+ODT matrices (sRGB/Rec.709 primaries).
fn rrt_and_odt_fit(v: vec3f) -> vec3f {
    let a = v * (v + 0.0245786) - 0.000090537;
    let b = v * (0.983729 * v + 0.4329510) + 0.238081;
    return a / b;
}

fn aces_hill(color: vec3f) -> vec3f {
    let aces_in = mat3x3f(
        vec3f(0.59719, 0.07600, 0.02840),
        vec3f(0.35458, 0.90834, 0.13383),
        vec3f(0.04823, 0.01566, 0.83777),
    );
    let aces_out = mat3x3f(
        vec3f(1.60475, -0.10208, -0.00327),
        vec3f(-0.53108, 1.10813, -0.07276),
        vec3f(-0.07367, -0.00605, 1.07602),
    );
    let c = aces_in * max(color, vec3f(0.0));
    return clamp(aces_out * rrt_and_odt_fit(c), vec3f(0.0), vec3f(1.0));
}

fn bloom_threshold(c: vec3f) -> vec3f {
    let l = max(max(c.r, c.g), c.b);
    let knee = 0.5;
    let soft = clamp(l - 1.0 + knee, 0.0, 2.0 * knee);
    let contrib = max(l - 1.0, (soft * soft) / (4.0 * knee + 1e-4));
    return c * (contrib / max(l, 1e-4));
}

@fragment
fn tone_map(input: Fullscreen) -> @location(0) vec4f {
    var lens_alpha = 1.0;
    if post.lens.w > 0.5 {
        let dist = distance(input.position.xy, post.lens.xy);
        if dist > post.lens.z + 1.0 {
            discard;
        }
        lens_alpha = 1.0 - smoothstep(post.lens.z - 1.2, post.lens.z + 0.5, dist);
    }
    let extent = vec2i(textureDimensions(scene_color));
    let image_position = input.uv * vec2f(extent) - 0.5;
    // Align integer depth/AA/bloom taps with the bilinear sample center.
    let center = clamp(vec2i(floor(image_position + 0.5)), vec2i(0), extent - 1);
    var color = textureSampleLevel(scene_color, linear_clamp, input.uv, 0.0).rgb;
    // At reduced resolution the bilinear upscale already softens edges.
    if post.settings.y > 0.0 || all(vec2f(extent) >= 0.75 * post.output_size.xy) {
        let n = load(center + vec2i(0, -1));
        let s = load(center + vec2i(0, 1));
        let e = load(center + vec2i(1, 0));
        let w = load(center + vec2i(-1, 0));
        let lo = min(min(luminance(n), luminance(s)), min(luminance(e), luminance(w)));
        let hi = max(max(luminance(n), luminance(s)), max(luminance(e), luminance(w)));
        let edge = smoothstep(0.08, 0.35, (hi - lo) / max(hi, 0.1));
        let neighbor = select((e + w) * 0.5, (n + s) * 0.5,
            abs(luminance(e) - luminance(w)) < abs(luminance(n) - luminance(s)));
        color = mix(color, neighbor, edge * 0.28);

        if post.settings.y > 0.0 {
            // Reuse the AA cross and gather four bilinear footprints on the outer ring.
            let step_uv = vec2f(2.5) / vec2f(extent);
            let outer = textureSampleLevel(scene_color, linear_clamp, input.uv + step_uv, 0.0).rgb
                + textureSampleLevel(scene_color, linear_clamp, input.uv - step_uv, 0.0).rgb
                + textureSampleLevel(scene_color, linear_clamp, input.uv + vec2f(step_uv.x, -step_uv.y), 0.0).rgb
                + textureSampleLevel(scene_color, linear_clamp, input.uv + vec2f(-step_uv.x, step_uv.y), 0.0).rgb;
            let halo = bloom_threshold((n + s + e + w) * 0.25) * 0.6 + bloom_threshold(outer * 0.25) * 0.4;
            color += halo * post.settings.y;
        }
    }

    // Skip depth fetch, ray reconstruction and scattering on clear frames.
    let smoke_count = min(u32(max(post.settings.w, 0.0)), 16u);
    if smoke_count > 0u {
        let depth = textureLoad(scene_depth, center, 0);
        let ndc = vec2f(input.uv.x * 2.0 - 1.0, 1.0 - input.uv.y * 2.0);
        let world = post.inverse_view_projection * vec4f(ndc, depth, 1.0);
        let ortho_origin = post.inverse_view_projection * vec4f(ndc, 0.0, 1.0);
        let world_w = select(world.w, 1.0, abs(world.w) < 1e-6);
        let origin_w = select(ortho_origin.w, 1.0, abs(ortho_origin.w) < 1e-6);
        let origin = select(post.eye.xyz, ortho_origin.xyz / origin_w, post.eye.w > 0.5);
        let delta = world.xyz / world_w - origin;
        let length_ray = length(delta);
        let direction = delta / max(length_ray, 0.000001);
        var optical_depth = 0.0;
        for (var i = 0u; i < smoke_count; i += 1u) {
            let sphere = post.spheres[i];
            let offset = sphere.xyz - origin;
            let projection = dot(offset, direction);
            let orthogonal = offset - projection * direction;
            let discriminant = sphere.w * sphere.w - dot(orthogonal, orthogonal);
            if discriminant > 0.0 {
                let half = sqrt(discriminant);
                let path = max(0.0, min(length_ray, projection + half) - max(0.0, projection - half));
                optical_depth += path * post.densities[i].x;
            }
        }
        // Henyey-Greenstein forward-scattering approximation for volumetric smoke tint.
        let key_dir = normalize(vec3f(0.4, 0.8, 0.45));
        let cos_theta = dot(direction, key_dir);
        let g = 0.45;
        let hg = (1.0 - g * g) / max(4.0 * 3.14159265 * pow(max(1.0 + g * g - 2.0 * g * cos_theta, 0.01), 1.5), 0.1);
        let smoke_albedo = vec3f(0.18, 0.21, 0.24) + vec3f(0.14, 0.12, 0.10) * clamp(hg, 0.0, 1.0);
        color = mix(smoke_albedo, color, exp(-optical_depth));
    }
    color = min(color * post.settings.x, vec3f(1000.0));
    let mapped = aces_hill(color) * lens_alpha;
    return vec4f(select(mapped, srgb(mapped), post.settings.z > 0.5), 1.0);
}
