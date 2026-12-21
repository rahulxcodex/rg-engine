struct Post {
    inverse_view_projection: mat4x4f,
    eye: vec4f,
    settings: vec4f, // exposure, bloom, manual sRGB encode, smoke count
    lens: vec4f, // center in output pixels, radius, enabled
    spheres: array<vec4f, 16>,
    densities: array<vec4f, 16>,
};

@group(0) @binding(0) var<uniform> post: Post;
@group(0) @binding(1) var scene_color: texture_2d<f32>;
@group(0) @binding(2) var scene_depth: texture_depth_2d;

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

fn sample_scene(coordinate: vec2f) -> vec3f {
    let index = vec2i(floor(coordinate));
    let blend = fract(coordinate);
    return mix(mix(load(index), load(index + vec2i(1, 0)), blend.x),
        mix(load(index + vec2i(0, 1)), load(index + vec2i(1, 1)), blend.x), blend.y);
}

fn luminance(color: vec3f) -> f32 {
    return dot(color, vec3f(0.2126, 0.7152, 0.0722));
}

fn srgb(color: vec3f) -> vec3f {
    return select(1.055 * pow(max(color, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055,
        color * 12.92, color <= vec3f(0.0031308));
}

@fragment
fn tone_map(input: Fullscreen) -> @location(0) vec4f {
    if post.lens.w > 0.5 && distance(input.position.xy, post.lens.xy) > post.lens.z {
        discard;
    }
    let extent = vec2i(textureDimensions(scene_color));
    let image_position = input.uv * vec2f(extent) - 0.5;
    let center = clamp(vec2i(input.uv * vec2f(extent)), vec2i(0), extent - 1);
    var color = sample_scene(image_position);
    let n = load(center + vec2i(0, -1));
    let s = load(center + vec2i(0, 1));
    let e = load(center + vec2i(1, 0));
    let w = load(center + vec2i(-1, 0));
    let lo = min(min(luminance(n), luminance(s)), min(luminance(e), luminance(w)));
    let hi = max(max(luminance(n), luminance(s)), max(luminance(e), luminance(w)));
    let edge = smoothstep(0.08, 0.35, (hi - lo) / max(hi, 0.1));
    let neighbor = select((e + w) * 0.5, (n + s) * 0.5,
        abs(luminance(e) - luminance(w)) < abs(luminance(n) - luminance(s)));
    color = mix(color, neighbor, edge * 0.25);

    let halo = (load(center + vec2i(3, 3)) + load(center + vec2i(-3, 3))
        + load(center + vec2i(3, -3)) + load(center + vec2i(-3, -3))) * 0.25;
    color += max(halo - vec3f(1.0), vec3f(0.0)) * post.settings.y;

    let depth = textureLoad(scene_depth, center, 0);
    let ndc = vec2f(input.uv.x * 2.0 - 1.0, 1.0 - input.uv.y * 2.0);
    let world = post.inverse_view_projection * vec4f(ndc, depth, 1.0);
    let ortho_origin = post.inverse_view_projection * vec4f(ndc, 0.0, 1.0);
    let origin = select(post.eye.xyz, ortho_origin.xyz / ortho_origin.w, post.eye.w > 0.5);
    let delta = world.xyz / world.w - origin;
    let length_ray = length(delta);
    let direction = delta / max(length_ray, 0.000001);
    var optical_depth = 0.0;
    for (var i = 0u; i < u32(post.settings.w); i += 1u) {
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
    color = mix(vec3f(0.19, 0.22, 0.25), color, exp(-optical_depth));
    color = min(color * post.settings.x, vec3f(1000.0));
    let mapped = clamp((color * (2.51 * color + 0.03)) / (color * (2.43 * color + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
    return vec4f(select(mapped, srgb(mapped), post.settings.z > 0.5), 1.0);
}
