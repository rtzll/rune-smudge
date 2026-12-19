// One quad per letter. A zero-size tile samples the solid texel used by the bars.
@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;

struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}

@vertex fn vs(
    @builtin(vertex_index) i: u32,
    @location(0) rect: vec4f,
    @location(1) tile: vec4f,
    @location(2) rotation: vec2f,
) -> Vertex {
    let c = array(
        vec2f(0, 0), vec2f(1, 0), vec2f(1, 1),
        vec2f(1, 1), vec2f(0, 1), vec2f(0, 0),
    )[i];
    let offset = (c - 0.5) * rect.zw;
    let pos = rect.xy + mat2x2f(rotation, vec2f(-rotation.y, rotation.x)) * offset;
    let clip = vec4f(pos.x / 300., 1. - pos.y / 460., 0, 1);
    let uv = (tile.xy + c * tile.zw) / vec2f(textureDimensions(atlas));
    return Vertex(clip, uv);
}

// Sample four points in the pixel footprint so narrow strokes survive rotation.
@fragment fn fs(v: Vertex) -> @location(0) vec4f {
    let d = fwidth(v.uv) * 0.25;
    let a = textureSample(atlas, linear, v.uv - d).r
          + textureSample(atlas, linear, v.uv + d).r
          + textureSample(atlas, linear, v.uv + vec2f(-d.x, d.y)).r
          + textureSample(atlas, linear, v.uv + vec2f(d.x, -d.y)).r;
    return vec4f(a * 0.25);
}
