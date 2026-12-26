@group(3) @binding(0) var<uniform> bounds: vec4<f32>;
@group(3) @binding(1) var fog_texture: texture_2d<f32>;
@group(3) @binding(2) var fog_sampler: sampler;
@group(3) @binding(3) var<uniform> anim: vec4<f32>;

struct FragmentInput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
};

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);

    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));

    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var q = p;

    for (var i = 0; i < 4; i++) {
        value += amplitude * value_noise(q);
        q = q * 2.03 + vec2<f32>(17.1, 9.7);
        amplitude *= 0.5;
    }

    return value;
}

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let world_xz = in.world_position.xz;
    let uv = (world_xz - bounds.xy) / bounds.zw;
    let mask = textureSample(fog_texture, fog_sampler, uv).r;

    // Break up the tile-based mask into wispy cloud edges. The local wind
    // vector points in a different direction across the map, so revealed fog
    // drifts apart unevenly.
    let t = anim.x;
    let local_wind = vec2<f32>(
        sin(world_xz.y * 0.21 + 1.7),
        cos(world_xz.x * 0.19 - 0.4),
    ) * 0.55;
    let broad = fbm(world_xz * 0.55 + local_wind * t + vec2<f32>(4.2, 1.7));
    let detail = fbm(world_xz * 1.7 - local_wind * t * 1.6 - vec2<f32>(9.1, 3.4));
    let density = mask + (broad - 0.5) * 0.55 + (detail - 0.5) * 0.18;

    let cloud = smoothstep(0.42, 0.72, density);
    if (cloud <= 0.01) {
        discard;
    }

    let light = clamp(0.35 + 0.45 * broad + 0.25 * detail, 0.0, 1.0);
    let deep = vec3<f32>(0.035, 0.045, 0.10);
    let lit = vec3<f32>(0.42, 0.46, 0.72);
    let color = mix(deep, lit, 0.25 + 0.75 * light);

    return vec4<f32>(color, cloud * 0.94);
}
