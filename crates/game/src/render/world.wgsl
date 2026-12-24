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
    mirror_view_proj: mat4x4f,
    water: vec4f,      // x: its height, y: 1 if the mirror was drawn, z: how many lamps there are
    lamps: array<vec4f, 6>, // where the nearest flames are, w: how brightly they shine
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
// Close-range surfaces shared by the whole game: 0 is wear, 1 ripples, the rest grain (red: how light, green and blue: slope).
@group(0) @binding(3) var layers: texture_2d_array<f32>;
@group(0) @binding(4) var layer_sampler: sampler;
@group(0) @binding(5) var mirror_tex: texture_2d<f32>;
@group(0) @binding(6) var mirror_sampler: sampler;

struct MaterialData {
    base: vec4f,
    emissive: vec4f, // w: cutoff
    params: vec4f,   // metallic, roughness, kind (1 water, 2 leaves, 3 skin, 4 hair, 5 eyes, 6 glass, 7 painted, 8 wet ground, 9 flame, 10 smoke), cloth
    grain: vec4f,    // layer, repeats, light and dark, slope: see surface.rs
    wear: vec4f,     // stains, dirt from the ground, moss, runs of rain
    motion: vec4f,   // x: how it moves: 1 hanging cloth, 2 a thing hung up, 3 a boat, 4 a flag, 5 leaves, 6 grass, 7 smoke, 8 fire
}
@group(1) @binding(0) var<uniform> mat: MaterialData;
@group(1) @binding(1) var albedo_tex: texture_2d<f32>;
@group(1) @binding(2) var normal_tex: texture_2d<f32>;
@group(1) @binding(3) var orm_tex: texture_2d<f32>;
@group(1) @binding(4) var tex_sampler: sampler;

fn is_kind(k: f32) -> bool { return abs(mat.params.z - k) < 0.5; }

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
    @location(11) tint: vec4f, // w: on people, their years
}
struct VOut {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) tangent: vec4f,
    @location(3) uv: vec2f,
    @location(4) color: vec4f,
    @location(5) high: f32, // metres above the ground at its foot
    @location(6) years: f32, // how far a person has aged since they were painted, 0 to 1
    @location(7) dye: vec4f, // cloth of another colour than painted: its hue, and how far this part takes it
    @location(8) colouring: f32, // hair and skin: 0 as painted, 1 dark, 2 red, 3 fair
}

/// The way the wind blows, over the ground.
const WIND = vec2f(0.64, 0.77);
/// How far a point is moved just now, and in w how much a hanging sheet leans there, for its shading.
fn motion(p: vec3f, give: f32, uv: vec2f) -> vec4f {
    let t = frame.eye.w;
    let k = i32(mat.motion.x + 0.5);
    if k == 0 { return vec4f(0.0); }
    // Gusts cross the place, so near things move together and far ones do not.
    let ph = dot(p.xz, vec2f(0.41, 0.53));
    let gust = 0.55 + 0.45 * sin(t * 0.43 - ph * 0.35) * sin(t * 0.29 + ph * 0.21);
    if k == 1 {
        let run = t * 3.3 - give * 3.4 + dot(p.xz, vec2f(1.9, 1.3));
        let loose = min(give, 0.7) * 0.055 * gust;
        let out = 0.085 * give / (1.0 + give) * gust * (0.45 + 0.55 * sin(t * 1.5 + ph)) + loose * sin(run);
        return vec4f(WIND.x * out, 0.4 * out * out, WIND.y * out, -loose * 3.4 * cos(run));
    }
    if k == 2 {
        let a = gust * (0.055 * sin(t * 1.9 + ph) + 0.025 * sin(t * 2.7 + ph * 2.0));
        return vec4f(WIND.x * a * give, 0.5 * a * a * give, WIND.y * a * give, 0.0);
    }
    if k == 3 {
        // The swell passes under the hull: it lifts one end before the other.
        return vec4f(0.0, 0.035 * sin(t * 0.9 + p.x * 0.55 + p.z * 0.4) + 0.02 * sin(t * 1.4 - p.x * 0.3 + p.z * 0.9), 0.0, 0.0);
    }
    if k == 4 {
        let run = t * 5.2 - give * 4.6 + ph;
        let far = min(give, 1.2);
        return vec4f(-0.04 * far, 0.05 * give * sin(t * 2.1 - give * 1.5 + ph), 0.11 * far * sin(run), 0.45 * min(give * 2.0, 1.0) * cos(run));
    }
    if k == 5 {
        let a = 0.035 * gust * clamp(give * 2.0 - 2.0, 0.0, 1.0);
        return vec4f(a * vec3f(sin(t * 1.7 + p.x * 1.3 + p.y), 0.4 * sin(t * 2.9 + p.x * 2.0), sin(t * 1.3 + p.z * 1.7 + p.y)), 0.0);
    }
    if k == 6 {
        let a = (1.0 - uv.y) * 0.06 * gust * (0.5 + sin(t * 2.2 + p.x * 1.4 + p.z * 1.1));
        return vec4f(WIND.x * a, 0.0, WIND.y * a, 0.0);
    }
    if k == 7 {
        let up = 1.0 - uv.y;
        let a = up * up * (0.55 * sin(t * 0.45 + ph - up * 2.0) + 0.6 * gust);
        return vec4f(WIND.x * a, 0.0, WIND.y * a, 0.0);
    }
    let a = 0.007 * sin(t * 9.0 + p.y * 24.0 + ph * 9.0);
    return vec4f(a, 0.5 * abs(a), -a, 0.0);
}

fn place(v: VIn, skin: mat4x4f) -> VOut {
    let model = mat4x4f(v.m0, v.m1, v.m2, v.m3) * skin;
    var world = (model * vec4f(v.position, 1.0)).xyz;
    // Vertex alpha is a length in steps of 5 cm: the height above the ground, less a metre, or how far below its fastening
    // a hanging thing is.
    let give = v.color.a * 12.75;
    let moved = motion(world, give, v.uv);
    world += moved.xyz;
    var o: VOut;
    o.world = world;
    o.clip = frame.view_proj * vec4f(world, 1.0);
    o.normal = (model * vec4f(v.normal, 0.0)).xyz;
    o.normal.y += dot(o.normal.xz, WIND) * moved.w;
    o.tangent = vec4f((model * vec4f(v.tangent.xyz, 0.0)).xyz, v.tangent.w);
    o.uv = v.uv;
    // Something set about in code may say with a tint below 0 that its colours are its own, not shade painted into the set.
    o.color = vec4f(v.color.rgb * v.tint.rgb, select(1.0, 0.0, v.tint.w < 0.0));
    let hung = mat.motion.x > 0.5 && mat.motion.x < 4.5 && abs(mat.motion.x - 3.0) > 0.5;
    o.high = select(give - 1.0, 12.0, hung);
    o.years = 0.0;
    o.dye = vec4f(0.0);
    o.colouring = 0.0;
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
    var still = v;
    still.tint = vec4f(1.0, 1.0, 1.0, 0.0); // On people this holds their dyes and years, not shade and wind.
    var o = place(still, skin_matrix(v));
    o.color.a = 0.0; // No snow settles on people.
    o.years = fract(v.tint.w) * v.color.a; // Fur does not age with its wearer.
    o.dye = vec4f(v.tint.rgb, select(v.color.a, 0.0, all(v.tint.rgb == vec3f(1.0))));
    o.colouring = floor(v.tint.w);
    return o;
}
// Winter leaves few on the twigs. Steady in space, so nothing flickers.
fn fallen(uv: vec2f) -> bool {
    return is_kind(2.0) && frame.shadow.w > 0.0 && noise(uv * 23.0) < 0.55;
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
fn grain(p: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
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

const FLAME = vec3f(1.0, 0.47, 0.15);
/// What a flame gives and how it wavers.
fn burning(i: i32) -> f32 {
    let t = frame.eye.w + f32(i) * 7.3;
    return frame.lamps[i].w * (0.92 + 0.05 * sin(t * 7.1) + 0.05 * sin(t * 11.7 + 1.0));
}
/// The warm light of the lanterns, candles and fires about, falling off softly to nothing at seven metres.
fn lamplight(world: vec3f, n: vec3f) -> vec3f {
    var c = 0.0;
    for (var i = 0; i < i32(frame.water.z); i++) {
        let to = frame.lamps[i].xyz - world;
        let d2 = dot(to, to);
        let reach = max(1.0 - d2 / 49.0, 0.0);
        let facing = max((dot(n, to) / sqrt(d2 + 1e-4) + 0.3) / 1.3, 0.0);
        c += burning(i) * facing * reach * reach / (0.7 + d2);
    }
    return FLAME * c * 6.0;
}
/// The glow a flame leaves in damp air, by how near the line of sight passes it.
fn glow(world: vec3f) -> vec3f {
    let to = world - frame.eye.xyz;
    let far = length(to);
    let dir = to / max(far, 0.001);
    var c = 0.0;
    for (var i = 0; i < i32(frame.water.z); i++) {
        let lamp = frame.lamps[i].xyz - frame.eye.xyz;
        let off = lamp - dir * clamp(dot(lamp, dir), 0.0, far);
        let d2 = dot(off, off);
        c += burning(i) * (0.55 * 0.012 / (d2 + 0.012) + 0.10 * 0.25 / (d2 + 0.25)) * max(1.0 - d2 / 9.0, 0.0);
    }
    return FLAME * c;
}

fn haze(color: vec3f, world: vec3f) -> vec3f {
    let to = world - frame.eye.xyz;
    let d = length(to);
    let dir = to / max(d, 0.001);
    let amount = 1.0 - exp(-max(d - 12.0, 0.0) * frame.sky_color.w);
    let sun = pow(max(dot(dir, frame.sun_dir.xyz), 0.0), 4.0);
    let tone = mix(vec3f(0.40, 0.49, 0.64), vec3f(0.95, 0.78, 0.58), sun * 0.6) * hour();
    return mix(color, tone, amount) + glow(world);
}

/// Sky without its clouds, for whatever is too rough to show them.
fn dull_sky(d: vec3f) -> vec3f {
    let sun = max(dot(d, frame.sun_dir.xyz), 0.0);
    let open = mix(vec3f(0.62, 0.66, 0.72), vec3f(0.24, 0.36, 0.62), sqrt(max(d.y, 0.0))) * hour();
    // Below the horizon lie roofs and ground, not light.
    return mix(frame.ground_color.rgb * 0.45, open, smoothstep(-0.25, 0.15, d.y)) + frame.sun_color.rgb * 0.10 * pow(sun, 6.0);
}

const SHORE: f32 = 8.0; // metres at which the map of the banks ends
/// `banks`: red is the distance from the nearest wall or bank, green the water piled up before a
/// pier, blue the nearness of a hull.
fn water(world: vec3f, banks: vec3f) -> vec3f {
    let t = frame.eye.w;
    let p = world.xz;
    let to = frame.eye.xyz - world;
    let far = length(to);
    let v = to / far;
    // The map is read as a colour, which bends its scale. That suits the shelving bed; foam needs true metres.
    let shore = banks.r * SHORE;
    let metres = pow(banks.r, 0.4545) * SHORE;
    // Wind presses in patches: some reaches lie smooth and dark, others are ruffled.
    let patches = textureSample(layers, layer_sampler, p * vec2f(0.013, 0.031) + vec2f(t * 0.004, 0.0), 0).rb;
    let gust = smoothstep(0.30, 0.72, patches.r);
    let a = textureSample(layers, layer_sampler, p * 0.085 + vec2f(-t * 0.035, t * 0.004), 1).rgb - 0.5;
    let b = textureSample(layers, layer_sampler, vec2f(p.y, -p.x) * 0.23 + vec2f(t * 0.012, t * 0.075), 1).rgb - 0.5;
    let c = textureSample(layers, layer_sampler, (p + p.yx * vec2f(0.6, -0.6)) * 0.61 + vec2f(-t * 0.19, t * 0.10), 1).rgb - 0.5;
    let calm = smoothstep(0.0, 1.6, shore) * 0.6 + 0.4;
    let slope = (a.gb * 0.34 + vec2f(-b.b, b.g) * 0.30 + c.gb * 0.34) * (0.30 + 0.75 * gust + banks.g * 0.4) * calm;
    let n = normalize(vec3f(-slope.x, 1.0, -slope.y));
    let nv = max(dot(n, v), 0.02);
    // Far waves turn their near faces to the viewer, so the river never becomes a perfect mirror.
    let fresnel = 0.03 + 0.92 * pow(1.0 - nv, 4.0) / (1.0 + 0.5 * gust);

    // Its own colour: brown over the shelving bank, green, then nearly black in the channel.
    let depth = 1.0 - exp(-shore * 0.55);
    let height = a.r + b.r * 0.6 + c.r * 0.3;
    let body = mix(vec3f(0.070, 0.090, 0.060), vec3f(0.016, 0.046, 0.058), depth) * (1.0 + height * 0.9);
    let sun = sunlight(world, vec3f(0.0, 1.0, 0.0));
    let light = frame.sky_color.rgb * 1.2 + frame.sun_color.rgb * 0.06 * sun;
    var color = body * light * 1.5;

    var r = reflect(-v, n);
    r.y = abs(r.y);
    // Ruffled water gathers light from all about, and is never as blue as the zenith.
    let above = sky(r);
    var back = mix(above, vec3f(luminance(above)) * vec3f(0.96, 1.0, 1.06), 0.45);
    if frame.water.y > 0.5 {
        // The banks as drawn from below, broken by the waves: more up and down than sideways, as real water does.
        let reach = min(far * 0.22, 5.0);
        let q = frame.mirror_view_proj * vec4f(world + vec3f(-slope.x, 0.0, -slope.y) * reach, 1.0);
        let uv = q.xy / q.w * vec2f(0.5, -0.5) + 0.5;
        let smear = vec2f(0.0, 0.012 * (0.3 + gust));
        let m = 0.5 * (textureSampleLevel(mirror_tex, mirror_sampler, uv + smear, 0.0) + textureSampleLevel(mirror_tex, mirror_sampler, uv - smear, 0.0));
        back = back * (1.0 - m.a) + m.rgb / max(1.02 - m.rgb, vec3f(0.02));
    }
    color = mix(color, back, fresnel);

    // A moored hull shuts out the sky about itself, and sends out a faint ripple or two.
    let hull = banks.b * banks.b;
    color *= 1.0 - 0.60 * hull;
    color *= 1.0 + 0.10 * banks.b * (1.0 - banks.b) * sin(banks.b * 26.0 + t * 1.3);

    // How many metres of water one pixel covers. What is finer than that is given as its mean, or it would shimmer.
    let pixel = far * 0.0018 / max(v.y, 0.03);
    let fine = 1.0 - smoothstep(0.02, 0.14, pixel);
    // The sun lies on the water in sparks near by and as a broad path far off.
    let half = max(dot(reflect(-v, n), frame.sun_dir.xyz), 0.0);
    color += frame.sun_color.rgb * sun * (pow(half, 420.0) * 5.0 * fine + pow(half, 40.0) * 0.10);

    // A thin broken line of foam along walls and piers, stronger where a pier meets the current.
    let froth = textureSample(layers, layer_sampler, p * 0.20 + slope * 0.12 + vec2f(-t * 0.02, 0.0), 0).b;
    let broken = mix(0.35, smoothstep(0.40, 0.68, froth), fine);
    let lap = metres + height * 0.10 + 0.03 * sin(t * 0.9 + p.x * 0.7);
    let foam = smoothstep(0.65 + banks.g * 0.35, 0.15, lap) * broken * (0.72 + 0.20 * banks.g);
    let lit = frame.sky_color.rgb * 0.5 + frame.sun_color.rgb * 0.18 * sun;
    return mix(color, vec3f(0.55, 0.55, 0.51) * lit, foam);
}

fn luminance(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }

/// Skin, hair and eyes. A key light, the sky, and a cool light from behind, so that a head stands off its background.
fn person(world: vec3f, gn: vec3f, n: vec3f, along: vec3f, view: vec3f, albedo: vec3f, orm: vec3f, strand: f32) -> vec3f {
    let l = frame.sun_dir.xyz;
    let nv = clamp(dot(n, view), 0.001, 1.0);
    let raw = dot(n, l);
    // The first centimetre lies inside the head's own shadow map error; step out of it toward the light.
    let sun = sunlight(world + l * 0.012, gn);
    let key = frame.sun_color.rgb;
    let up = 0.5 + 0.5 * n.y;
    let ambient = mix(frame.ground_color.rgb, frame.sky_color.rgb, up);
    // The fill hangs over the viewer's shoulder on the sunny side, as in the rest of the scene.
    let to_fill = frame.eye.xyz + l * 1.6 - world;
    let fill_d = length(to_fill);
    let fill_l = to_fill / fill_d;
    // After dark it is the lamp the player carries, a little softer on a face than on a wall.
    let lamp = mix(vec3f(1.9, 1.15, 0.60), key * 0.13, smoothstep(0.0, 0.75, frame.ground_color.w));
    let fill = lamp * pow(clamp(1.0 - fill_d / 7.0, 0.0, 1.0), 1.5);
    let back = normalize(vec3f(-l.x, 0.35, -l.z));
    let rim = pow(1.0 - nv, 2.5) * clamp(dot(n, back) * 0.7 + 0.4, 0.0, 1.0) * frame.sky_color.rgb * orm.r;

    if is_kind(4.0) {
        // Kajiya's two highlights: one from the surface of the strands, one tinted from inside them, each shifted along the lock.
        let t1 = normalize(along + n * (0.10 + (strand - 0.4) * 0.6));
        let t2 = normalize(along + n * (-0.16 + (strand - 0.4) * 0.6));
        let soft = clamp((raw + 0.35) / 1.35, 0.0, 1.0);
        var c = albedo / 3.14159 * key * soft * soft * sun;
        c += ((vec3f(0.006) + albedo * 0.07) * lobe(t1, l, view, 60.0) + albedo * 0.18 * lobe(t2, l, view, 14.0)) * key * soft * sun;
        let warm = clamp((dot(n, fill_l) + 0.3) / 1.3, 0.0, 1.0);
        c += (albedo * warm + ((vec3f(0.012) + albedo * 0.10) * lobe(t1, fill_l, view, 40.0) + albedo * 0.18 * lobe(t2, fill_l, view, 10.0))) * fill * 1.4;
        c += albedo * ambient * (0.45 + 0.55 * up) + rim * (0.05 + albedo * 0.8);
        return c;
    }
    if is_kind(5.0) {
        // The upper lid and its lashes shade the ball, wherever the eye turns under them.
        let lid = mix(1.0, 0.30, smoothstep(-0.05, 0.36, gn.y));
        var c = albedo * (key / 3.14159 * clamp((raw + 0.25) / 1.25, 0.0, 1.0) * sun + ambient * 0.75 + fill * 1.2) * lid;
        // One light in a wet eye: the bright part of the sky, on the side the sun is on.
        let wet = reflect(-view, n);
        let aside = normalize(cross(vec3f(0.0, 1.0, 0.0), view));
        let window = normalize(view + vec3f(0.0, 0.36, 0.0) + aside * clamp(dot(aside, l) * 2.5, -1.0, 1.0) * 0.34);
        let shine = frame.sky_color.rgb * 1.6 + key * (0.10 + 0.25 * sun);
        c += shine * (smoothstep(0.955, 0.985, dot(wet, window)) * 1.5 + 0.02 * clamp(wet.y + 0.2, 0.0, 1.0) * lid);
        return c;
    }
    // Skin. Red light travels farther under it: the edge of a shadow glows and never ends in grey.
    let spread = vec3f(0.34, 0.16, 0.10);
    let through = clamp((vec3f(raw) + spread) / (1.0 + spread), vec3f(0.0), vec3f(1.0));
    let lit = through * mix(through, vec3f(1.0), 0.35) * pow(vec3f(sun), vec3f(0.75, 1.0, 1.1));
    var c = albedo / 3.14159 * key * lit;
    let near = clamp((vec3f(dot(n, fill_l)) + spread) / (1.0 + spread), vec3f(0.0), vec3f(1.0));
    let open = mix(vec3f(orm.r), sqrt(vec3f(orm.r)) * vec3f(1.0, 0.86, 0.80), 0.6);
    c += albedo * near * fill * open;
    c += albedo * ambient * open;
    // Two layers of shine: the broad one of skin and a tighter one of its oil.
    let rough = clamp(orm.g, 0.3, 1.0);
    let f = 0.028 + 0.35 * pow(1.0 - nv, 5.0);
    let h = normalize(view + l);
    let hf = normalize(view + fill_l);
    c += f * key * max(raw, 0.0) * sun * (0.75 * gloss(max(dot(n, h), 0.0), rough) + 0.25 * gloss(max(dot(n, h), 0.0), rough * 0.62)) * 0.40;
    c += f * fill * 3.5 * gloss(max(dot(n, hf), 0.0), rough * 0.9) * orm.r;
    c += rim * (0.06 + albedo * 0.35);
    return c;
}
fn lobe(t: vec3f, l: vec3f, v: vec3f, sharp: f32) -> f32 {
    let th = dot(t, normalize(l + v));
    return smoothstep(-1.0, 0.0, th) * pow(sqrt(max(1.0 - th * th, 0.0)), sharp);
}
fn gloss(nh: f32, rough: f32) -> f32 {
    let a2 = rough * rough * rough * rough;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    return a2 / (3.14159 * d * d);
}

struct Weathered { albedo: vec3f, normal: vec3f, rough: f32, open: f32 }
/// Grain at arm's length, and what rain, earth and time have done to a wall, a roof or a floor.
fn weathered(v: VOut, gn: vec3f, tg: vec3f, along: vec3f, n0: vec3f, albedo0: vec3f) -> Weathered {
    // Laid by the world along the axis the face looks down.
    let q = abs(gn);
    let flat_lying = q.y > 0.68;
    let side = q.x > q.z;
    var uv_world = vec2f(select(v.world.x, v.world.z, side), -v.world.y);
    var u_axis = select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), side);
    var v_axis = vec3f(0.0, 1.0, 0.0);
    if flat_lying {
        uv_world = v.world.xz;
        u_axis = vec3f(1.0, 0.0, 0.0);
        v_axis = vec3f(0.0, 0.0, -1.0);
    }
    var uv = v.uv * mat.grain.y;
    if mat.grain.y < 0.0 { uv = uv_world * -mat.grain.y; } else { u_axis = tg; v_axis = along; }
    let g = textureSample(layers, layer_sampler, uv, i32(mat.grain.x + 0.5)).rgb;
    let w = textureSample(layers, layer_sampler, uv_world * vec2f(0.19, 0.17), 0).rgb;

    let bend = (g.gb * 2.0 - 1.0) * mat.grain.w;
    var n = normalize(n0 + u_axis * bend.x + v_axis * bend.y);
    var albedo = albedo0 * (1.0 + (g.r - 0.5) * 2.0 * mat.grain.z);
    var rough = 1.0 + (0.5 - g.r) * 0.5;

    // Broad stains, warm and cool, so that no two stretches of wall are alike.
    let stain = (w.r - 0.5) * mat.wear.x;
    albedo *= 1.0 + stain * 0.55;
    albedo *= mix(vec3f(1.0), vec3f(1.10, 1.0, 0.86), clamp(-stain * 2.0, -0.6, 0.8));
    // Rain runs down from sills and eaves.
    let upright = clamp(1.0 - abs(gn.y) * 1.6, 0.0, 1.0);
    let run = smoothstep(0.55, 0.85, w.g) * upright * mat.wear.w;
    albedo *= 1.0 - run * vec3f(0.22, 0.235, 0.25);
    // Moss where wet lies longest: on ledges, near the ground, in the hollows of the grain.
    let ledge = smoothstep(0.35, 0.85, gn.y) * 0.5 + smoothstep(1.6, 0.0, v.high) * 0.35;
    let moss = smoothstep(0.68, 0.92, w.b * 0.7 + ledge * 0.45 - (g.r - 0.5) * 0.7 + stain * 0.2) * mat.wear.z;
    albedo = mix(albedo, vec3f(0.085, 0.105, 0.030) * (0.6 + g.r), moss * 0.6);
    // Mud splashed up from the street, and less sky at the foot of a wall.
    let high = max(v.high, 0.0);
    let splash = exp(-high * 3.2) * upright * mat.wear.y;
    albedo = mix(albedo, vec3f(0.105, 0.075, 0.048) * (0.7 + 0.6 * g.r), clamp(splash * (0.45 + 0.9 * (1.0 - w.b)), 0.0, 0.8));
    let open = 1.0 - 0.55 * exp(-high * 6.0) * upright;
    // Stone the river reaches is dark, green and shining.
    let over = v.world.y - frame.water.x;
    if over < 1.2 {
        let edge = 0.30 + (w.r - 0.5) * 0.5 + (w.g - 0.5) * 0.35;
        let wet = smoothstep(edge + 0.10, edge - 0.10, over);
        albedo = mix(albedo, albedo * vec3f(0.40, 0.42, 0.36), wet);
        albedo = mix(albedo, vec3f(0.028, 0.040, 0.014), smoothstep(0.26, 0.02, over) * 0.75);
        rough *= 1.0 - 0.62 * wet;
    }
    return Weathered(albedo, n, rough, open);
}

/// Leaded panes: each lies a little askew and throws back its own piece of sky. After sunset some rooms are lit.
fn glass(v: VOut, gn: vec3f, n: vec3f, view: vec3f, pane: vec3f, shade: f32) -> vec3f {
    let day = frame.ground_color.w;
    let r = reflect(-view, n);
    let fresnel = 0.09 + 0.85 * pow(1.0 - max(dot(n, view), 0.0), 4.0);
    let houses = frame.ground_color.rgb * 0.25 + frame.sky_color.rgb * 0.08;
    // The other side of the street stands in the lower part of the reflection.
    let seen = mix(houses, sky(normalize(vec3f(r.x, max(r.y, 0.02), r.z))), smoothstep(0.02, 0.22, r.y));
    var c = pane * (frame.sky_color.rgb * 0.5 + frame.sun_color.rgb * 0.06) * shade + seen * fresnel * mix(0.35, 1.0, shade);
    let l = frame.sun_dir.xyz;
    c += frame.sun_color.rgb * pow(max(dot(r, l), 0.0), 180.0) * 2.0 * sunlight(v.world, gn);
    let room = hash(floor(v.high * 20.0 + vec2f(20.5, 23.5)));
    let lamp = (1.0 - smoothstep(0.55, 0.98, day)) * step(0.45, room);
    let candle = 0.92 + 0.08 * sin(frame.eye.w * (2.0 + room * 3.0) + room * 40.0);
    return c + vec3f(1.0, 0.47, 0.13) * lamp * candle * (0.35 + luminance(pane) * 9.0);
}

@fragment fn fs_main(v: VOut, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    // The iris lies a little way behind the clear front of the eye, which bulges from the ball.
    let on_eye = vec2f(v.uv.x * 2.0 - 1.0, 1.0 - v.uv.y * 2.0);
    var bulge = 0.0;
    var uv = v.uv;
    if is_kind(5.0) {
        bulge = smoothstep(0.62, 0.40, length(on_eye));
        let gaze = normalize(v.normal);
        let across = normalize(v.tangent.xyz - gaze * dot(gaze, v.tangent.xyz) + vec3f(1e-5));
        let to = normalize(frame.eye.xyz - v.world);
        uv += vec2f(-dot(to, across), dot(to, cross(gaze, across) * v.tangent.w)) * 0.07 * bulge;
    }
    let texel = textureSample(albedo_tex, tex_sampler, uv);
    let nm = textureSample(normal_tex, tex_sampler, v.uv).xyz * 2.0 - 1.0;
    let orm = textureSample(orm_tex, tex_sampler, v.uv);
    // Hair, leaves and tracery: the edge covers part of a pixel instead of ending in steps.
    let cutout = mat.emissive.w > 0.0;
    let alpha = texel.a * mat.base.a;
    let edge = fwidth(alpha);
    var cover = 1.0;
    if cutout {
        cover = clamp((alpha - mat.emissive.w) / max(edge, 0.001) + 0.5, 0.0, 1.0);
        // Far strands melt into a share of the pixel; a fine grain keeps that share from falling into steps.
        if is_kind(4.0) { cover = clamp(alpha * 1.25 + (grain(v.clip.xy) - 0.5) * 0.24 - 0.06, 0.0, 1.0); }
        if cover <= 0.0 { discard; }
    }
    if is_kind(10.0) {
        // Puffs that rise, spread and thin out. A fine grain hides the few steps the edges of a pixel allow.
        let up = 1.0 - v.uv.y;
        let t = frame.eye.w;
        let side = (v.uv.x * 2.0 - 1.0);
        let at = vec2f(side * (0.7 + up * 0.8) + dot(v.normal.xz, vec2f(3.0)), sqrt(up) * 5.0 - t * 0.55) + floor(v.world.xz * 0.08) * 7.0;
        let puff = noise(at) * 0.62 + noise(at * 2.3 + vec2f(0.0, -t * 0.3)) * 0.38;
        let there = smoothstep(0.18 + up * 0.30, 0.75 + up * 0.2, puff * (1.15 - side * side * 0.85));
        cover = clamp(there * (1.0 - up * up) * smoothstep(0.0, 0.03, up) * 0.55 + (grain(v.clip.xy) - 0.5) * 0.25 * there, 0.0, 1.0);
        if cover < 0.02 { discard; }
        let lit = (frame.sky_color.rgb * 0.8 + frame.sun_color.rgb * 0.16) * mix(0.28, 0.48, puff);
        return vec4f(finish(haze(lit, v.world)), cover);
    }
    if fallen(v.uv) { discard; }
    if is_kind(1.0) { return vec4f(finish(haze(water(v.world, texel.rgb), v.world)), 1.0); }

    // Shade painted into the set is sky that does not reach a corner. The sun, with shadows of its own, still does.
    // People carry their colours whole.
    let painted = max(max(v.color.r, v.color.g), max(v.color.b, 0.01));
    let shade = select(mix(1.0, painted, v.color.a), 1.0, is_kind(7.0) || is_kind(8.0));
    var albedo = texel.rgb * mat.base.rgb * select(v.color.rgb / shade, vec3f(1.0), is_kind(8.0));
    let view = normalize(frame.eye.xyz - v.world);
    // Hair and leaves carry the normals of the mass they belong to, so the side of the strip does not matter.
    var gn = normalize(v.normal);
    if cutout { gn = normalize(gn + view * max(0.15 - dot(gn, view), 0.0)); } else if !front { gn = -gn; }
    // Where a fold of cloth turns its smoothed normal from the viewer, no sky may shine off it.
    if mat.params.w > 0.0 { gn = normalize(gn + view * max(0.10 - dot(gn, view), 0.0)); }
    let tg = normalize(v.tangent.xyz - gn * dot(gn, v.tangent.xyz) + vec3f(1e-5));
    let along = cross(gn, tg) * v.tangent.w;
    // The years cut every line of the face a little deeper.
    let cut = select(1.0, 1.0 + v.years * 0.45, is_kind(3.0));
    let round = on_eye * bulge * 0.5;
    var n = normalize(tg * (nm.x * cut + round.x) + along * (nm.y * cut + round.y) + gn * nm.z);
    if v.years > 0.0 && is_kind(4.0) {
        // Hair turns grey lock by lock.
        let lock = noise(vec2f(v.uv.x * 70.0 + v.color.r * 90.0, v.uv.y * 0.12));
        albedo = mix(albedo, texel.rgb * vec3f(0.40, 0.385, 0.365), smoothstep(1.0 - v.years * 1.15, 1.25 - v.years * 0.8, lock) * 0.9);
    }
    if v.colouring > 0.5 && is_kind(4.0) {
        albedo *= select(select(vec3f(1.55, 1.40, 1.15), vec3f(1.20, 0.72, 0.46), v.colouring < 2.5), vec3f(0.40, 0.38, 0.38), v.colouring < 1.5);
    }
    if v.colouring > 0.5 && is_kind(3.0) {
        albedo *= select(vec3f(1.04, 1.01, 0.99), vec3f(0.86, 0.81, 0.76), v.colouring < 1.5);
    }
    if mat.params.w > 0.0 && !cutout { albedo = mix(albedo, v.dye.rgb * luminance(albedo), v.dye.a); }
    if is_kind(3.0) || is_kind(4.0) || is_kind(5.0) {
        let own = person(v.world, gn, n, along, view, albedo, orm.rgb, luminance(texel.rgb));
        return vec4f(finish(haze(own + albedo * lamplight(v.world, gn) * orm.r, v.world)), cover);
    }
    var rough_by = 1.0;
    var near_ground = 1.0;
    if mat.grain.x >= 0.0 {
        let s = weathered(v, gn, tg, along, n, albedo);
        albedo = s.albedo;
        n = s.normal;
        rough_by = s.rough;
        near_ground = s.open;
    }
    if is_kind(6.0) {
        // Panes are painted bluer than the frame about them.
        let pane = smoothstep(0.0, 0.004, texel.b - texel.r * 1.05);
        if pane > 0.5 { return vec4f(finish(haze(glass(v, gn, n, view, albedo, shade), v.world)), 1.0); }
    }
    if is_kind(9.0) {
        // Bright at the heart, red at the edge, and pale beside the sun.
        let heart = pow(max(dot(gn, view), 0.0), 2.0);
        let fire = mat.emissive.rgb * (0.30 + 1.1 * heart) + vec3f(0.9, 0.62, 0.28) * pow(heart, 3.0);
        return vec4f(finish(haze(fire * mix(1.15, 0.7, frame.ground_color.w), v.world)), 1.0);
    }
    var pool = 0.0;
    if is_kind(8.0) {
        // Rain left standing. The colour of a vertex is how near the middle of the puddle it is: at the rim this is the
        // ground itself, then damp stone, then water, out of which the higher stones stand.
        let near = v.color.r + (noise(v.world.xz * 3.1) - 0.5) * 0.35 + (noise(v.world.xz * 11.0) - 0.5) * 0.12;
        let damp = smoothstep(0.12, 0.40, near);
        pool = 0.85 * smoothstep(0.58, 0.72, near - (luminance(texel.rgb) - 0.16) * 1.3);
        albedo *= 1.0 - 0.55 * damp - 0.2 * pool;
        rough_by *= mix(1.0, 0.55, damp);
        n = normalize(mix(n, vec3f(0.0, 1.0, 0.0), pool));
    }
    // Snow lies on what faces the sky. The painted shade under roofs keeps it out of rooms.
    let ragged = noise(v.world.xz * 1.7 + v.world.y) * 0.25;
    var open_sky = smoothstep(0.62, 0.85, dot(v.color.rgb, vec3f(0.333)) + (ragged - 0.125) * 0.8);
    if is_kind(8.0) { open_sky = 1.0; }
    let snow = max(frame.shadow.w, 0.0) * v.color.a * open_sky * smoothstep(0.45 + ragged, 0.72 + ragged, n.y) * smoothstep(0.15, 0.40, gn.y);
    if is_kind(2.0) && frame.shadow.w > 0.0 { albedo = vec3f(0.10, 0.075, 0.06); }
    // The leaves are painted for October. From March to August the same leaf is green, the bright ones youngest.
    if is_kind(2.0) && frame.shadow.w < 0.0 {
        let young = clamp(dot(albedo, vec3f(0.45, 0.45, 0.10)) * 2.2, 0.0, 1.0);
        albedo = mix(vec3f(0.018, 0.045, 0.010), vec3f(0.17, 0.26, 0.045), young);
    }
    albedo = mix(albedo, vec3f(0.80, 0.84, 0.90), snow);
    let l = frame.sun_dir.xyz;
    let h = normalize(view + l);
    let metal = orm.b * mat.params.x * (1.0 - snow);
    pool *= 1.0 - snow;
    let rough = clamp(mix(mix(orm.g * mat.params.y * rough_by, 0.06, pool), 0.85, snow), 0.06, 1.0);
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
    // A wall sees more of the sky than of the street, so its shaded side is cool.
    let sky_share = select(sky_part, sqrt(sky_part), mat.grain.x >= 0.0);
    let ambient = mix(frame.ground_color.rgb, frame.sky_color.rgb, sky_share) + frame.ground_color.rgb * bounce * 0.5;
    // Warm light thrown back onto the faces near the player, as a painter would place it: soft, short and without a shadow.
    let to_fill = frame.eye.xyz + frame.sun_dir.xyz * 1.6 - v.world;
    let fill_d = length(to_fill);
    let fill_l = to_fill / fill_d;
    let wrap = clamp((dot(n, fill_l) + 0.35) / 1.35, 0.0, 1.0);
    // After dark the player carries a light.
    let carried = mix(vec3f(2.6, 1.5, 0.7), frame.sun_color.rgb * 0.16, smoothstep(0.0, 0.75, frame.ground_color.w));
    let fill = carried * wrap * pow(clamp(1.0 - fill_d / 7.0, 0.0, 1.0), 1.5);
    color += albedo * (1.0 - metal * 0.6) * fill + f0 * fill * pow(max(dot(n, normalize(view + fill_l)), 0.0), 24.0) * (1.0 - rough) * 4.0;
    let grazing = pow(1.0 - nv, 5.0) * select(1.0, 0.15, cutout || mat.params.w > 0.0);
    // Walls and wood are too dull to show a cloud, and cover most of the picture: they get the cheap sky.
    var above = vec3f(0.0);
    if mat.grain.x >= 0.0 && pool <= 0.0 { above = dull_sky(reflect(-view, n)); } else { above = sky(reflect(-view, n)); }
    let mirror = mix(ambient, above, 1.0 - rough);
    color += (albedo * (1.0 - metal) * ambient + (f0 + (max(vec3f(1.0 - rough), f0) - f0) * grazing) * mirror) * orm.r * mix(0.12, 1.0, shade) * near_ground;
    color += albedo * (1.0 - metal) * lamplight(v.world, n) * mix(0.5, 1.0, shade);
    // Wool and velvet catch light at their edges.
    color += mat.params.w * albedo * pow(1.0 - nv, 3.0) * (ambient * 1.5 + frame.sun_color.rgb * lit * 0.35);
    color += mat.emissive.rgb;
    return vec4f(finish(haze(color, v.world)), cover);
}

struct DepthOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs_shadow_static(v: VIn) -> DepthOut { let o = place(v, identity()); return DepthOut(o.clip, o.uv); }
@vertex fn vs_shadow_skinned(v: VIn) -> DepthOut { let o = place(v, skin_matrix(v)); return DepthOut(o.clip, o.uv); }
@fragment fn fs_shadow(v: DepthOut) {
    if is_kind(10.0) { discard; }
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
    return vec4f(finish(mix(vec3f(0.55, 0.60, 0.70) * hour(), sky(d), smoothstep(-0.02, 0.10, d.y)) + glow(frame.eye.xyz + d * 60.0)), 1.0);
}

/// The banks as the water throws them back: colour, sun and sky, without grain. Squeezed into 0..1 for the picture.
@fragment fn fs_mirror(v: VOut) -> @location(0) vec4f {
    let texel = textureSample(albedo_tex, tex_sampler, v.uv);
    if texel.a * mat.base.a < mat.emissive.w || v.world.y < frame.water.x || fallen(v.uv) { discard; }
    let n = normalize(v.normal);
    var albedo = texel.rgb * mat.base.rgb * v.color.rgb;
    if is_kind(2.0) && frame.shadow.w < 0.0 { albedo = mix(vec3f(0.018, 0.045, 0.010), vec3f(0.17, 0.26, 0.045), clamp(luminance(albedo) * 2.5, 0.0, 1.0)); }
    let open_sky = smoothstep(0.62, 0.85, dot(v.color.rgb, vec3f(0.333)));
    albedo = mix(albedo, vec3f(0.80, 0.84, 0.90), max(frame.shadow.w, 0.0) * open_sky * smoothstep(0.5, 0.75, n.y));
    let p = frame.sun_view_proj[1] * vec4f(v.world + n * 0.09, 1.0);
    let uv = p.xy * vec2f(0.5, -0.5) + 0.5;
    var sun = textureSampleCompareLevel(shadow_map, shadow_sampler, uv, 1, p.z);
    if any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) { sun = 1.0; }
    let ambient = mix(frame.ground_color.rgb, frame.sky_color.rgb, 0.5 + 0.5 * n.y);
    let c = albedo * (frame.sun_color.rgb / 3.14159 * max(dot(n, frame.sun_dir.xyz), 0.0) * sun + ambient) + mat.emissive.rgb;
    let h = haze(c, v.world);
    return vec4f(h / (1.0 + h), 1.0);
}
