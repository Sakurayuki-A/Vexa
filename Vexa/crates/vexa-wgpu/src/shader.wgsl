struct Uniform
{
    screen: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniform;
@group(1) @binding(0) var t: texture_2d<f32>;
@group(1) @binding(1) var s: sampler;

struct VsIn
{
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) local: vec2<f32>,
    @location(4) size: vec2<f32>,
    @location(5) radius: f32,
    @location(6) border: f32,
    @location(7) border_color: vec4<f32>,
    @location(8) smoothing: f32,
};

struct VsOut
{
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) local: vec2<f32>,
    @location(3) size: vec2<f32>,
    @location(4) radius: f32,
    @location(5) border: f32,
    @location(6) border_color: vec4<f32>,
    @location(7) smoothing: f32,
};

@vertex
fn vs_main(input: VsIn) -> VsOut
{
    var out: VsOut;
    let ndc = vec2<f32>(
        input.pos.x / u.screen.x * 2.0 - 1.0,
        1.0 - input.pos.y / u.screen.y * 2.0,
    );
    out.position = vec4<f32>(ndc, 0.0, 1.0);
    out.uv = input.uv;
    out.color = input.color;
    out.local = input.local;
    out.size = input.size;
    out.radius = input.radius;
    out.border = input.border;
    out.border_color = input.border_color;
    out.smoothing = input.smoothing;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32
{
    let q = abs(p) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn sd_continuous_box(p: vec2<f32>, half: vec2<f32>, r: f32, smoothing: f32) -> f32
{
    let rounded = sd_rounded_box(p, half, r);
    if (smoothing <= 0.0 || r <= 0.0)
    {
        return rounded;
    }
    let q = abs(p) - half + vec2<f32>(r);
    if (q.x <= 0.0 || q.y <= 0.0)
    {
        return rounded;
    }
    let n = 2.0 + smoothing * 4.0;
    let superellipse = pow(pow(q.x, n) + pow(q.y, n), 1.0 / n);
    return superellipse - r;
}

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32>
{
    let texel = textureSample(t, s, input.uv);
    let base = input.color * texel;

    if (input.radius < 0.0)
    {
        if (base.a <= 0.001)
        {
            discard;
        }
        return base;
    }

    let half = input.size * 0.5;
    let p = input.local - half;
    let outer = sd_continuous_box(p, half, input.radius, input.smoothing);
    let outer_cov = 1.0 - smoothstep(-0.75, 0.75, outer);

    var result = base;
    if (input.border > 0.0)
    {
        let inner_half = max(half - vec2<f32>(input.border), vec2<f32>(0.0));
        let inner_radius = max(input.radius - input.border, 0.0);
        let inner = sd_continuous_box(p, inner_half, inner_radius, input.smoothing);
        let inner_cov = 1.0 - smoothstep(-0.75, 0.75, inner);

        let fill = vec4<f32>(base.rgb, base.a * inner_cov);
        let border = vec4<f32>(input.border_color.rgb, input.border_color.a * max(outer_cov - inner_cov, 0.0));
        let alpha = border.a + fill.a * (1.0 - border.a);
        if (alpha <= 0.001)
        {
            discard;
        }
        let rgb = (border.rgb * border.a + fill.rgb * fill.a * (1.0 - border.a)) / alpha;
        return vec4<f32>(rgb, alpha);
    }

    result.a *= outer_cov;
    if (result.a <= 0.001)
    {
        discard;
    }
    return result;
}