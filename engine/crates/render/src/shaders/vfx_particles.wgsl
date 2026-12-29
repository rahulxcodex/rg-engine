// Runtime VFX flipbook & sound-pulse shader.
// Blend state contract: PREMULTIPLIED ALPHA — pipeline MUST use (One, OneMinusSrcAlpha).
// Iteration 2: half-texel atlas cell inset to prevent mip/bilinear bleed, seamless loop wrapping,
//              and animated pulse phase via grid_and_time.z.

struct VfxParams {
    view_projection: mat4x4f,
    camera_right: vec4f,
    camera_up: vec4f,
    grid_and_time: vec4f,  // xy = atlas cols/rows (e.g. 4, 4), z = time_s, w = mode (0=flipbook, 1=sound_pulse, 2=looping_flipbook)
    tint_color: vec4f,
};

@group(0) @binding(0) var<uniform> vfx: VfxParams;
@group(1) @binding(0) var atlas_tex: texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler: sampler;

struct ParticleInput {
    @location(0) corner: vec2f,         // [-0.5..0.5] quad corner
    @location(1) world_center: vec4f,   // xyz = pos, w = size_m
    @location(2) state: vec4f,          // x = frame_progress [0..1], y = alpha, z = rotation_rad, w = pulse_square_flag
};

struct ParticleOutput {
    @builtin(position) clip_pos: vec4f,
    @location(0) uv_a: vec2f,
    @location(1) uv_b: vec2f,
    @location(2) blend: f32,
    @location(3) alpha: f32,
};

fn frame_uv(local_uv: vec2f, frame_idx: f32, cols: f32, rows: f32, tex_size: vec2f) -> vec2f {
    let idx = floor(clamp(frame_idx, 0.0, cols * rows - 1.0));
    let cx = idx % cols;
    let cy = floor(idx / cols);
    let half_texel = vec2f(0.5, 0.5) / max(tex_size, vec2f(1.0, 1.0));
    let cell_min = vec2f(cx / cols, cy / rows) + half_texel;
    let cell_max = vec2f((cx + 1.0) / cols, (cy + 1.0) / rows) - half_texel;
    return mix(cell_min, cell_max, clamp(local_uv, vec2f(0.0, 0.0), vec2f(1.0, 1.0)));
}

@vertex
fn vfx_vertex(in: ParticleInput) -> ParticleOutput {
    let cr = cos(in.state.z);
    let sr = sin(in.state.z);
    let rot_corner = vec2f(
        in.corner.x * cr - in.corner.y * sr,
        in.corner.x * sr + in.corner.y * cr,
    ) * in.world_center.w;

    let world = in.world_center.xyz
              + vfx.camera_right.xyz * rot_corner.x
              + vfx.camera_up.xyz * rot_corner.y;

    let local_uv = in.corner + vec2f(0.5, 0.5);
    let tex_size = vec2f(textureDimensions(atlas_tex));
    var out: ParticleOutput;
    out.clip_pos = vfx.view_projection * vec4f(world, 1.0);

    let mode = u32(vfx.grid_and_time.w);
    if mode == 1u {
        // SoundPulse 2x1 mask: left = square pulse, right = round pulse
        let col = select(1.0, 0.0, in.state.w > 0.5);
        let half_texel = vec2f(0.5, 0.5) / max(tex_size, vec2f(1.0, 1.0));
        let u0 = col * 0.5 + half_texel.x;
        let u1 = (col + 1.0) * 0.5 - half_texel.x;
        out.uv_a = vec2f(mix(u0, u1, local_uv.x), mix(half_texel.y, 1.0 - half_texel.y, local_uv.y));
        out.uv_b = out.uv_a;
        out.blend = 0.0;
        let shimmer = 0.90 + 0.10 * sin(vfx.grid_and_time.z * 6.0);
        out.alpha = in.state.y * shimmer;
    } else {
        let cols = max(vfx.grid_and_time.x, 1.0);
        let rows = max(vfx.grid_and_time.y, 1.0);
        let total = cols * rows;
        let raw_prog = select(clamp(in.state.x, 0.0, 0.999), fract(in.state.x + vfx.grid_and_time.z * 0.25), mode == 2u);
        let f = raw_prog * total;
        let f_next = select(min(f + 1.0, total - 1.0), (floor(f) + 1.0) % total, mode == 2u);
        out.uv_a = frame_uv(local_uv, f, cols, rows, tex_size);
        out.uv_b = frame_uv(local_uv, f_next, cols, rows, tex_size);
        out.blend = fract(f);
        out.alpha = in.state.y;
    }
    return out;
}

@fragment
fn vfx_fragment(in: ParticleOutput) -> @location(0) vec4f {
    let sample_a = textureSample(atlas_tex, atlas_sampler, in.uv_a);
    let sample_b = textureSample(atlas_tex, atlas_sampler, in.uv_b);
    let col = mix(sample_a, sample_b, in.blend) * vfx.tint_color;
    let out_a = col.a * in.alpha;
    if out_a < 0.005 {
        discard;
    }
    // Premultiplied alpha output: requires BlendFactor::One / OneMinusSrcAlpha
    return vec4f(col.rgb * out_a, out_a);
}
