struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) color: vec4f,
};

@vertex
fn hud_vertex(@location(0) position: vec2f, @location(1) color: vec4f) -> Vertex {
    var output: Vertex;
    output.position = vec4f(position, 0.0, 1.0);
    output.color = color;
    return output;
}

@fragment
fn hud_fragment(input: Vertex) -> @location(0) vec4f {
    return input.color;
}
