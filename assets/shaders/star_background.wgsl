@group(2) @binding(0) var<uniform> params: vec4<f32>;

struct FragmentInput {
    @builtin(position) position: vec4<f32>,
    @location(2) uv: vec2<f32>,
};

fn pcg2d(v_in: vec2<u32>) -> vec2<u32> {
    var v = v_in * 1664525u + 1013904223u;
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v = v ^ (v >> vec2<u32>(16u));
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v = v ^ (v >> vec2<u32>(16u));
    return v;
}

fn hash22(cell: vec2<i32>, salt: u32) -> vec2<f32> {
    let u = pcg2d(bitcast<vec2<u32>>(cell) ^ vec2<u32>(salt, salt * 0x9e3779b9u));
    return vec2<f32>(u) * (1.0 / 4294967296.0);
}

fn hash21(cell: vec2<i32>, salt: u32) -> f32 {
    return hash22(cell, salt).x;
}

fn smootherstep_vec2(f: vec2<f32>) -> vec2<f32> {
    return f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
}

fn grad2(cell: vec2<i32>, offset: vec2<f32>, salt: u32) -> f32 {
    let angle = hash21(cell, salt) * 6.28318530718;
    let g = vec2<f32>(cos(angle), sin(angle));
    return dot(g, offset);
}

fn gradient_noise(p: vec2<f32>, salt: u32) -> f32 {
    let i_f = floor(p);
    let i = vec2<i32>(i_f);
    let f = p - i_f;
    let u = smootherstep_vec2(f);

    let a = grad2(i + vec2<i32>(0, 0), f - vec2<f32>(0.0, 0.0), salt);
    let b = grad2(i + vec2<i32>(1, 0), f - vec2<f32>(1.0, 0.0), salt);
    let c = grad2(i + vec2<i32>(0, 1), f - vec2<f32>(0.0, 1.0), salt);
    let d = grad2(i + vec2<i32>(1, 1), f - vec2<f32>(1.0, 1.0), salt);

    let n = mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
    return n * 0.70710678 + 0.5;
}

fn fbm(p: vec2<f32>, salt: u32) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var q = p;
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);

    for (var i = 0u; i < 4u; i++) {
        value += amplitude * gradient_noise(q, salt + i * 1013u);
        q = rot * q * 2.03 + vec2<f32>(17.1, 9.7);
        amplitude *= 0.5;
    }

    return value;
}

fn star_layer(uv: vec2<f32>, cells: f32, salt: u32) -> f32 {
    let p = uv * cells;
    let base_f = floor(p);
    let base = vec2<i32>(base_f);
    let local = p - base_f;

    var acc = 0.0;
    for (var dy = -1; dy <= 1; dy++) {
        for (var dx = -1; dx <= 1; dx++) {
            let offset = vec2<i32>(dx, dy);
            let cell = base + offset;

            let exists = hash21(cell, salt + 17u);
            if (exists < 0.80) {
                continue;
            }

            let center = vec2<f32>(offset) + hash22(cell, salt + 53u);
            let dist = length(local - center);
            // Меньший радиус ядра и ореола
            let core = smoothstep(0.028, 0.0, dist);
            let halo = smoothstep(0.085, 0.0, dist) * 0.12;
            let size = 0.35 + 0.45 * hash21(cell, salt + 97u);

            acc += (core + halo) * size;
        }
    }

    return acc;
}

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    // `y` shifts nebula coordinates, `z`/`w` carry the 32-bit salt as two
    // exact 16-bit halves (f32 cannot hold all 32 bits of an arbitrary seed).
    let seed = params.y;
    let seed_salt = (u32(round(params.z)) << 16u) | u32(round(params.w));

    // Небо строго в нулях
    let sky = vec3<f32>(0.0, 0.0, 0.0);

    // Туманность: белые облака / дымка с range без mix на константу
    let nebula_a = fbm(uv * 3.0 + vec2<f32>(seed, 1.7), seed_salt ^ 0x1234u);
    let nebula_b = fbm(uv * 6.0 - vec2<f32>(2.3, seed), seed_salt ^ 0x5678u);
    let nebula_raw = nebula_a * 0.7 + nebula_b * 0.3;
    let nebula_min = 0.35;
    let nebula_max = 0.80;
    let nebula_range = clamp((nebula_raw - nebula_min) / (nebula_max - nebula_min), 0.0, 1.0);
    let nebula = nebula_range * nebula_range * (3.0 - 2.0 * nebula_range);

    let nebula_white = vec3<f32>(1.0, 1.0, 1.0);

    var color = sky + nebula_white * nebula * 0.24;

    // Звёзды: мельче и с красно-золотым оттенком
    let stars = star_layer(uv, 32.0, seed_salt + 1u)
        + star_layer(uv, 64.0, seed_salt + 13u) * 0.60
        + star_layer(uv, 110.0, seed_salt + 31u) * 0.30;

    let red_gold_tint = vec3<f32>(1.0, 0.42, 0.08);
    color += red_gold_tint * stars * 3.4 * params.x;

    let px = vec2<i32>(in.position.xy);
    let dither = (hash21(px, 0x7f4a7c15u) + hash21(px, 0x94d049bbu) - 1.0) / 255.0;
    color = max(color + vec3<f32>(dither), vec3<f32>(0.0));

    return vec4<f32>(color, 1.0);
}
