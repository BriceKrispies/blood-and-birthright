// Scales the world image to the window. The interface is drawn over it at native resolution.
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;
struct Out { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Out(vec4f(p * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), p);
}
@fragment fn fs(v: Out) -> @location(0) vec4f {
    // The page behind the canvas must never show through: hair writes its coverage as alpha.
    return vec4f(textureSample(image, smooth_sampler, v.uv).rgb, 1.0);
}
@fragment fn fs_encode(v: Out) -> @location(0) vec4f {
    let c = textureSample(image, smooth_sampler, v.uv).rgb;
    return vec4f(select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c < vec3f(0.0031308)), 1.0);
}
