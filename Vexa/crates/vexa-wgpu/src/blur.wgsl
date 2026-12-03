struct BlurUniform
{
    texel: vec2<f32>,
    direction: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0) var source_texture: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(0) @binding(2) var<uniform> uniforms: BlurUniform;

struct VsOut
{
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut
{
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    let p = positions[index];
    var out: VsOut;
    out.position = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32>
{
    let step = uniforms.texel * uniforms.direction * 0.25;
    let weights = array<f32, 5>(
        0.227027,
        0.1945946,
        0.1216216,
        0.054054,
        0.016216
    );
    var color = textureSample(source_texture, source_sampler, input.uv) * weights[0];
    for (var index: i32 = 1; index < 5; index = index + 1)
    {
        let offset = step * f32(index);
        color += textureSample(source_texture, source_sampler, input.uv + offset) * weights[index];
        color += textureSample(source_texture, source_sampler, input.uv - offset) * weights[index];
    }
    return color;
}