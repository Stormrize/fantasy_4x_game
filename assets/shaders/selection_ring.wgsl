@group(3) @binding(0) var<uniform> ring_color: vec4<f32>;
@group(3) @binding(1) var<uniform> params: vec4<f32>;

struct FragmentInput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(2) uv: vec2<f32>,
};

/// The ring mesh already follows the ragged island outline; `uv.x` goes from
/// the inner edge (`0`) to the outer highlight edge (`1`).
@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let ring_ratio = clamp(params.z / max(params.y, 0.001), 0.03, 0.30);
    let t = in.uv.x;

    let inner_edge = max(0.45 - ring_ratio, 0.05);
    let band = smoothstep(0.0, inner_edge, t) * smoothstep(1.0, 0.72, t);
    let glow = smoothstep(0.0, 0.20, t) * smoothstep(0.92, 0.30, t) * 0.35;
    let alpha = clamp(band + glow, 0.0, 1.0) * 0.92;
    if (alpha <= 0.01) {
        discard;
    }

    let color = ring_color.rgb * (1.1 + band * 0.9);
    return vec4<f32>(color, alpha);
}
