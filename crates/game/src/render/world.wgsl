// The world is lit, fogged and tone mapped in one pass, so a phone never stores an HDR image.
struct Frame {
    view_proj: mat4x4f,
    inv_view_proj: mat4x4f,
    sun_view_proj: array<mat4x4f, 2>,
    eye: vec4f,        // w: seconds
    sun_dir: vec4f,    // toward the sun
    sun_color: vec4f,  // w: exposure
    sky_color: vec4f,  // w: fog density
    ground_color: vec4f,
    shadow: vec4f,     // x: texel, y: near range, z: far range, w: snow
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

struct MaterialData {
    base: vec4f,
    emissive: vec4f, // w: cutoff
    params: vec4f,   // metallic, roughness, 1 for water and 2 for leaves, cloth
}
@group(1) @binding(0) var<uniform> mat: MaterialData;
@group(1) @binding(1) var albedo_tex: texture_2d<f32>;
@group(1) @binding(2) var normal_tex: texture_2d<f32>;
@group(1) @binding(3) var orm_tex: texture_2d<f32>;
@group(1) @binding(4) var tex_sampler: sampler;

struct Bones { m: array<mat4x4f, 80> }
@group(2) @binding(0) var<uniform> bones: Bones;

struct VIn {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) tangent: vec4f,
    @location(3) uv: vec2f,
    @location(4) color: vec4f,
    @location(5) joints: vec4u,
    @location(6) weights: vec4f,
    @location(7) m0: vec4f,
    @location(8) m1: vec4f,
    @location(9) m2: vec4f,
    @location(10) m3: vec4f,
    @location(11) tint: vec4f, // w: how far cloth and leaves move in the wind
}
struct VOut {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) tangent: vec4f,
    @location(3) uv: vec2f,
    @location(4) color: vec4f,
}

fn place(v: VIn, skin: mat4x4f) -> VOut {
    let model = mat4x4f(v.m0, v.m1, v.m2, v.m3) * skin;
    var world = (model * vec4f(v.position, 1.0)).xyz;
    let t = frame.eye.w;
    // Vertex alpha is stiffness: 1 is fixed, 0 moves freely.
    let sway = v.tint.w * (1.0 - v.color.a);
    world += sway * vec3f(sin(t * 1.7 + world.x * 1.3 + world.y), 0.25 * sin(t * 2.9 + world.x), sin(t * 1.3 + world.z * 1.7 + world.y));
    var o: VOut;
    o.world = world;
    o.clip = frame.view_proj * vec4f(world, 1.0);
    o.normal = (model * vec4f(v.normal, 0.0)).xyz;
    o.tangent = vec4f((model * vec4f(v.tangent.xyz, 0.0)).xyz, v.tangent.w);
    o.uv = v.uv;
    o.color = vec4f(v.color.rgb * v.tint.rgb, 1.0);
    return o;
}
fn skin_matrix(v: VIn) -> mat4x4f {
    return bones.m[v.joints.x] * v.weights.x + bones.m[v.joints.y] * v.weights.y
        + bones.m[v.joints.z] * v.weights.z + bones.m[v.joints.w] * v.weights.w;
}
fn identity() -> mat4x4f {
    return mat4x4f(vec4f(1.0, 0.0, 0.0, 0.0), vec4f(0.0, 1.0, 0.0, 0.0), vec4f(0.0, 0.0, 1.0, 0.0), vec4f(0.0, 0.0, 0.0, 1.0));
}
@vertex fn vs_static(v: VIn) -> VOut { return place(v, identity()); }
@vertex fn vs_skinned(v: VIn) -> VOut {
    var o = place(v, skin_matrix(v));
    o.color.a = 0.0; // No snow settles on people.
    return o;
}
// Winter leaves few on the twigs. Steady in space, so nothing flickers.
fn fallen(uv: vec2f) -> bool {
    return mat.params.z > 1.5 && frame.shadow.w > 0.0 && noise(uv * 23.0) < 0.55;
}

fn hash(p: vec2f) -> f32 {
    let q = fract(p * vec2f(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}
fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2f) -> f32 {
    return noise(p) * 0.5 + noise(p * 2.03 + 7.1) * 0.25 + noise(p * 4.1 + 3.7) * 0.125 + noise(p * 8.2 + 1.9) * 0.0625;
}

/// How bright the sky and the far haze are at this hour.
fn hour() -> vec3f {
    let day = frame.ground_color.w;
    return mix(vec3f(0.045, 0.065, 0.13), mix(vec3f(0.62, 0.50, 0.58), vec3f(1.0), smoothstep(0.7, 1.0, day)), smoothstep(0.0, 0.75, day));
}

fn sky(d: vec3f) -> vec3f {
    let up = max(d.y, 0.0);
    let sun = max(dot(d, frame.sun_dir.xyz), 0.0);
    var c = mix(vec3f(0.62, 0.66, 0.72), vec3f(0.10, 0.24, 0.55), pow(up, 0.5)) * hour();
    c += frame.sun_color.rgb * (0.10 * pow(sun, 6.0) + 0.25 * pow(sun, 60.0));
    // Low autumn cloud, drawn out toward the horizon.
    let p = d.xz / (up + 0.18) * 1.6 + vec2f(frame.eye.w * 0.004, 0.0);
    let cover = smoothstep(0.42, 0.68, fbm(p)) * smoothstep(0.0, 0.12, up);
    let lit = mix(vec3f(0.55, 0.58, 0.66), vec3f(1.05, 0.96, 0.86), smoothstep(0.35, 0.8, fbm(p + frame.sun_dir.xz * 0.25))) * hour();
    return mix(c, lit, cover * 0.75);
}

fn shadow_layer(world: vec3f, n: vec3f, layer: i32, bias: f32) -> f32 {
    let p = frame.sun_view_proj[layer] * vec4f(world + n * bias, 1.0);
    let uv = p.xy * vec2f(0.5, -0.5) + 0.5;
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || p.z > 1.0 { return 1.0; }
    var s = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            s += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2f(f32(x), f32(y)) * frame.shadow.x * 1.2, layer, p.z);
        }
    }
    return s / 9.0;
}
fn sunlight(world: vec3f, n: vec3f) -> f32 {
    let d = distance(world, frame.eye.xyz);
    if d < frame.shadow.y {
        let near = shadow_layer(world, n, 0, 0.012);
        let edge = smoothstep(frame.shadow.y * 0.85, frame.shadow.y, d);
        if edge <= 0.0 { return near; }
        return mix(near, shadow_layer(world, n, 1, 0.09), edge);
    }
    return mix(shadow_layer(world, n, 1, 0.09), 1.0, smoothstep(frame.shadow.z * 0.85, frame.shadow.z, d));
}

fn finish(color: vec3f) -> vec3f {
    // Filmic curve, then a slight split tone: cool shadows, warm lights.
    let x = color * frame.sun_color.w;
    let m = clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
    let l = dot(m, vec3f(0.2126, 0.7152, 0.0722));
    // A little more weight in the darks and richer colour, as in the references.
    let rich = max(mix(vec3f(l), m, 1.16), vec3f(0.0));
    let deep = mix(rich, rich * rich * (3.0 - 2.0 * rich), 0.35);
    return deep * mix(vec3f(0.93, 0.98, 1.08), vec3f(1.05, 1.0, 0.93), smoothstep(0.0, 0.6, l));
}

fn haze(color: vec3f, world: vec3f) -> vec3f {
    let to = world - frame.eye.xyz;
    let d = length(to);
    let dir = to / max(d, 0.001);
    let amount = 1.0 - exp(-max(d - 12.0, 0.0) * frame.sky_color.w);
    let sun = pow(max(dot(dir, frame.sun_dir.xyz), 0.0), 4.0);
    let tone = mix(vec3f(0.40, 0.49, 0.64), vec3f(0.95, 0.78, 0.58), sun * 0.6) * hour();
    return mix(color, tone, amount);
}

fn water(world: vec3f) -> vec3f {
    let t = frame.eye.w;
    let p = world.xz;
    let e = 0.15;
    let a = p * vec2f(0.55, 1.1) + vec2f(t * 0.25, t * 0.1);
    let b = p * vec2f(1.9, 3.1) - vec2f(t * 0.3, -t * 0.22);
    let h = noise(a) + 0.35 * noise(b);
    let hx = noise(a + vec2f(e, 0.0)) + 0.35 * noise(b + vec2f(e, 0.0));
    let hz = noise(a + vec2f(0.0, e)) + 0.35 * noise(b + vec2f(0.0, e));
    let n = normalize(vec3f(-(hx - h) * 0.55, 1.0, -(hz - h) * 0.55));
    let v = normalize(frame.eye.xyz - world);
    let r = reflect(-v, n);
    let fresnel = 0.03 + 0.97 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let deep = vec3f(0.035, 0.075, 0.095);
    let glint = pow(max(dot(r, frame.sun_dir.xyz), 0.0), 220.0) * 6.0;
    return mix(deep, sky(normalize(vec3f(r.x, abs(r.y), r.z))), fresnel) + frame.sun_color.rgb * glint * sunlight(world, n);
}

@fragment fn fs_main(v: VOut, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    let texel = textureSample(albedo_tex, tex_sampler, v.uv);
    let nm = textureSample(normal_tex, tex_sampler, v.uv).xyz * 2.0 - 1.0;
    let orm = textureSample(orm_tex, tex_sampler, v.uv);
    // Hair, leaves and tracery: the edge covers part of a pixel instead of ending in steps.
    let cutout = mat.emissive.w > 0.0;
    let alpha = texel.a * mat.base.a;
    let edge = fwidth(alpha);
    var cover = 1.0;
    if cutout {
        cover = clamp((alpha - mat.emissive.w) / max(edge, 0.001) + 0.5, 0.0, 1.0);
        if cover <= 0.0 { discard; }
    }
    if fallen(v.uv) { discard; }
    if mat.params.z > 0.5 && mat.params.z < 1.5 { return vec4f(finish(haze(water(v.world), v.world)), 1.0); }

    // Shade painted into the set is sky that does not reach a corner. The sun, with shadows of its own, still does.
    // People carry their colours whole.
    let painted = max(max(v.color.r, v.color.g), max(v.color.b, 0.01));
    let shade = mix(1.0, painted, v.color.a);
    var albedo = texel.rgb * mat.base.rgb * v.color.rgb / shade;
    let view = normalize(frame.eye.xyz - v.world);
    // Hair and leaves carry the normals of the mass they belong to, so the side of the strip does not matter.
    var gn = normalize(v.normal);
    if cutout { gn = normalize(gn + view * max(0.15 - dot(gn, view), 0.0)); } else if !front { gn = -gn; }
    let tg = normalize(v.tangent.xyz - gn * dot(gn, v.tangent.xyz) + vec3f(1e-5));
    let n = normalize(tg * nm.x + cross(gn, tg) * v.tangent.w * nm.y + gn * nm.z);
    // Snow lies on what faces the sky. The painted shade under roofs keeps it out of rooms.
    let open_sky = smoothstep(0.62, 0.85, dot(v.color.rgb, vec3f(0.333)));
    let ragged = noise(v.world.xz * 1.7 + v.world.y) * 0.25;
    let snow = max(frame.shadow.w, 0.0) * v.color.a * open_sky * smoothstep(0.45 + ragged, 0.72 + ragged, n.y);
    if mat.params.z > 1.5 && frame.shadow.w > 0.0 { albedo = vec3f(0.10, 0.075, 0.06); }
    // The leaves are painted for October. From March to August the same leaf is green, the bright ones youngest.
    if mat.params.z > 1.5 && frame.shadow.w < 0.0 {
        let young = clamp(dot(albedo, vec3f(0.45, 0.45, 0.10)) * 2.2, 0.0, 1.0);
        albedo = mix(vec3f(0.018, 0.045, 0.010), vec3f(0.17, 0.26, 0.045), young);
    }
    albedo = mix(albedo, vec3f(0.80, 0.84, 0.90), snow);
    let l = frame.sun_dir.xyz;
    let h = normalize(view + l);
    let metal = orm.b * mat.params.x * (1.0 - snow);
    let rough = clamp(mix(orm.g * mat.params.y, 0.85, snow), 0.08, 1.0);
    let nl = max(dot(n, l), 0.0);
    let nv = max(dot(n, view), 0.001);
    let nh = max(dot(n, h), 0.0);
    let f0 = mix(vec3f(0.04), albedo, metal);
    let a2 = rough * rough * rough * rough;
    let den = nh * nh * (a2 - 1.0) + 1.0;
    let d = a2 / (3.14159 * den * den);
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    let g = 1.0 / ((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k) * 4.0);
    // Hair and leaves are loose: no hard shine off their edges.
    let f = f0 + (1.0 - f0) * pow(1.0 - max(dot(h, view), 0.0), 5.0) * select(1.0, 0.1, cutout);
    var lit = 0.0;
    if nl > 0.0 { lit = nl * sunlight(v.world, gn); }
    var color = (albedo * (1.0 - metal) / 3.14159 + f * d * g) * frame.sun_color.rgb * lit * mix(1.0, shade, 0.25);

    // Sky from above, warm stone bounce from below and from the sunny side.
    let sky_part = 0.5 + 0.5 * n.y;
    let bounce = max(dot(n, normalize(vec3f(-l.x, 0.1, -l.z))), 0.0);
    let ambient = mix(frame.ground_color.rgb, frame.sky_color.rgb, sky_part) + frame.ground_color.rgb * bounce * 0.5;
    // Warm light thrown back onto the faces near the player, as a painter would place it: soft, short and without a shadow.
    let to_fill = frame.eye.xyz + frame.sun_dir.xyz * 1.6 - v.world;
    let fill_d = length(to_fill);
    let fill_l = to_fill / fill_d;
    let wrap = clamp((dot(n, fill_l) + 0.35) / 1.35, 0.0, 1.0);
    // After dark the player carries a light.
    let carried = mix(vec3f(2.6, 1.5, 0.7), frame.sun_color.rgb * 0.16, smoothstep(0.0, 0.75, frame.ground_color.w));
    let fill = carried * wrap * pow(clamp(1.0 - fill_d / 7.0, 0.0, 1.0), 1.5);
    color += albedo * (1.0 - metal * 0.6) * fill + f0 * fill * pow(max(dot(n, normalize(view + fill_l)), 0.0), 24.0) * (1.0 - rough) * 4.0;
    let grazing = pow(1.0 - nv, 5.0) * select(1.0, 0.15, cutout);
    let mirror = mix(ambient, sky(reflect(-view, n)), 1.0 - rough);
    color += (albedo * (1.0 - metal) * ambient + (f0 + (max(vec3f(1.0 - rough), f0) - f0) * grazing) * mirror) * orm.r * mix(0.12, 1.0, shade);
    // Wool and velvet catch light at their edges.
    color += mat.params.w * albedo * pow(1.0 - nv, 3.0) * (ambient * 1.5 + frame.sun_color.rgb * lit * 0.35);
    color += mat.emissive.rgb;
    return vec4f(finish(haze(color, v.world)), cover);
}

struct DepthOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs_shadow_static(v: VIn) -> DepthOut { let o = place(v, identity()); return DepthOut(o.clip, o.uv); }
@vertex fn vs_shadow_skinned(v: VIn) -> DepthOut { let o = place(v, skin_matrix(v)); return DepthOut(o.clip, o.uv); }
@fragment fn fs_shadow(v: DepthOut) {
    if fallen(v.uv) { discard; }
    if textureSample(albedo_tex, tex_sampler, v.uv).a * mat.base.a < mat.emissive.w { discard; }
}

struct SkyOut { @builtin(position) clip: vec4f, @location(0) ndc: vec2f }
@vertex fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return SkyOut(vec4f(p, 1.0, 1.0), p);
}
@fragment fn fs_sky(v: SkyOut) -> @location(0) vec4f {
    let far = frame.inv_view_proj * vec4f(v.ndc, 1.0, 1.0);
    let d = normalize(far.xyz / far.w - frame.eye.xyz);
    return vec4f(finish(mix(vec3f(0.55, 0.60, 0.70) * hour(), sky(d), smoothstep(-0.02, 0.10, d.y))), 1.0);
}
