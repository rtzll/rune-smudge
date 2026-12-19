struct Params {
    viewport: vec2f,
    scale: f32,
    linear_output: f32,
    brush: vec2f,
    mending: f32,
    cap_pressed: f32,
    rotation: vec2f,
    canvas: vec2f,
}
@group(0) @binding(0) var ink: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
@group(0) @binding(2) var<uniform> u: Params;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(array(vec2f(-1, -1), vec2f(3, -1), vec2f(-1, 3))[i], 0, 1);
}

fn hash(p: vec2f) -> f32 {
    var a = fract(p.xyx * vec3f(.1031, .1030, .0973));
    a += dot(a, a.yzx + 33.33);
    return fract((a.x + a.y) * a.z);
}
fn noise(p: vec2f) -> f32 {
    let a = floor(p);
    let b = fract(p);
    let w = b * b * (3. - 2. * b);
    return mix(mix(hash(a), hash(a + vec2f(1, 0)), w.x),
               mix(hash(a + vec2f(0, 1)), hash(a + 1.), w.x), w.y);
}
fn sq(x: f32) -> f32 { return x * x; }
fn glow(x: f32, width: f32) -> f32 { return exp(-sq(x / width)); }
fn box(p: vec2f, halfSize: vec2f, r: f32) -> f32 {
    let d = abs(p) - halfSize + r;
    return length(max(d, vec2f(0))) + min(max(d.x, d.y), 0.) - r;
}
fn body(p: vec2f) -> f32 {
    let width = 278. - 15. * smoothstep(220., 810., p.y);
    let y = p.y - 12. * sq(p.x / 270.);
    return box(vec2f(p.x, y - 424.), vec2f(width, 392.), mix(105., 39., smoothstep(320., 565., y)));
}

// Sunlit, finely grained sand. Broad changes in light stay at the edges.
fn sand(p: vec2f) -> vec3f {
    let clumps = noise(p * .035) * .4 + noise(p * .009) * .6;
    let j = p + vec2f(noise(p * .81), noise(p * .81 + 5.));
    let fine = noise(j * 1.35) - .5;
    let grit = noise(j * .51);
    let flecks = smoothstep(.78, .97, grit) * .13 - smoothstep(.78, .98, 1. - grit) * .20;
    let warm = vec3f(.887, .798, .670) + vec3f(.094, .094, .116) * (clumps - .5);
    let relief = noise(p * .012) - noise(p * .012 + .17);
    let light = 1. - .14 * smoothstep(460., 760., p.y * .84 - p.x * .75) + .12 * relief;
    return warm * light + .14 * fine + flecks * .73 + .026 * (noise(p * .17) - .5);
}

// Small beads of water. One candidate per cell, with a denser spray at the edges.
fn bead(p: vec2f, spacing: f32, key: f32) -> vec3f {
    let ij = floor(p / spacing + key);
    let r = hash(ij + key);
    let delta = fract(p / spacing + key) - .22 - .56 * vec2f(hash(ij - 9.2), hash(ij + 7.13));
    let radius = spacing * (.037 + .125 * sq(hash(ij + 8.5)));
    let density = .075 + .43 * smoothstep(180., 252., abs(p.x)) + .33 * (1. - smoothstep(54., 107., p.y));
    let v = delta * spacing * vec2f(1., .88 + .20 * r);
    return vec3f(v / radius, select(0., radius, r < density));
}

fn mask(p: vec2f) -> f32 {
    return textureSampleLevel(ink, linear, (p + vec2f(u.canvas.x * 0.5, 0)) * (1. / u.canvas), 0.).r;
}

// Draw the molded plastic, print and refracting beads in bottle coordinates.
fn surface(p: vec2f, edge: f32, seam: f32, aa: f32) -> vec3f {
    let x = p.x;
    let y = p.y;
    let xn = x / 278.;
    let tooth = noise(p * 1.16) - .5;
    let shade = smoothstep(.35, 1., xn);
    let rim = glow(edge + 7., 4.);
    let bevel = glow(edge, 23.);
    let top = glow(y - 51. - 12. * xn * xn, 28.);
    var plastic = vec3f(.956, .948, .91);
    plastic += vec3f(.033, .035, .038) * glow(x + 130., 114.);
    plastic -= vec3f(.27, .235, .19) * shade + vec3f(.14, .08, .04) * glow(xn + .98, .10);
    plastic -= vec3f(.12, .09, .06) * smoothstep(550., 843., y);
    plastic += .085 * top - .085 * bevel + .058 * rim;
    plastic += vec3f(.096, .074, .053) * glow(edge, 11.);
    plastic += .015 * (noise(p * .035) - .5) + tooth * .025;
    // Mold line and softbox reflections on the rounded shoulders.
    let ridge = box(vec2f(x, y - 426. - 8. * xn * xn), vec2f(236. - 6. * smoothstep(200., 700., y), 364.), 55.);
    plastic += .037 * glow(ridge - 1., 1.4) - .043 * glow(ridge + 1., 1.35);
    plastic -= .16 * glow(seam, 10.) + .17 * glow(seam, 2.);
    let shine = .16 * glow(edge + 15., 3.) * smoothstep(.2, .8, -xn + top) + .075 * glow(x + 239., 10.)
        + .048 * glow(x - 248., 4.) + .06 * glow(edge + 4., 1.);
    let label = vec2f(x * (1. + .045 * sq(x / 270.)), y - (260. - y) * .038 * sq(x / 245.));
    let sticker = box(label - vec2f(-122, 689), vec2f(98., 68.), 2.);
    plastic -= .1 * glow(sticker - 1.6, 2.);
    plastic = mix(plastic, plastic * .93 + .087, 1. - smoothstep(-aa, aa, sticker));
    // A slightly uneven print edge and a faint halo where the pigment bled.
    let big = bead(p, 63., 3.7);
    let small = bead(p, 25., 18.6);
    var drop = small;
    if big.z > 0. && length(big.xy) < 1.6 { drop = big; }
    let d = length(drop.xy);
    let inside = select(0., 1. - smoothstep(.88, 1.04, d), drop.z > 0.);
    let refractOffset = drop.xy * drop.z * .38 * inside;
    let q = label - refractOffset + vec2f(tooth, noise(p * 1.25 + 3.) - .5) * .37;
    let blur = max(.32, aa * .57);
    let a = vec2f(blur, blur);
    let coverage = mask(q) * .36
        + .16 * (mask(q - a) + mask(q + a) + mask(q + vec2f(a.x, -a.y)) + mask(q + vec2f(-a.x, a.y)));
    let pigment = vec3f(.093, .184, .396) * (plastic + .09) + tooth * .043;
    var printed = mix(plastic, pigment, min(1., coverage * 1.23)) + shine;
    if drop.z > 0. && d < 1.6 && edge < -5. {
        let side = dot(drop.xy, vec2f(.71, .71));
        let occlusion = glow(length(drop.xy - .21) - .77, .31);
        let reflection = glow(length((drop.xy + vec2f(.34, .52)) * vec2f(.78, 1.)), .205);
        let glint = glow(d - .69, .18) * smoothstep(.13, .72, side);
        printed *= 1. - .25 * occlusion * (1. - inside);
        printed += inside * (.085 * side - .16 * glow(d - .82, .22) - .065 + .61 * reflection + .26 * glint);
    }
    let finger = length(label - u.brush);
    printed += mix(vec3f(-.055, -.05, -.03), vec3f(.08, .095, .135), u.mending) * glow(finger, 36.);
    return printed;
}

fn cap_color(x: f32, seam: f32, cap: f32, tooth: f32) -> vec3f {
    let xn = x / 278.;
    let dark = smoothstep(.32, .96, xn) + .52 * glow(x + 256., 21.);
    var lid = mix(vec3f(1., .485, .065), vec3f(.77, .21, .03), dark);
    lid += vec3f(.035, .12, .038) * glow(x + 155., 74.);
    lid += vec3f(.1, .30, .15) * glow(cap + 4., 2.5) - .20 * glow(cap, .95);
    lid += .13 * glow(x + 232., 9.) + .085 * glow(x - 247., 3.);
    lid += .18 * glow(seam - 75., 1.5) - .32 * glow(seam - 72., 1.8);
    lid += .013 * tooth - .065 * u.cap_pressed;
    return lid;
}

@fragment fn fs(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let v = (pixel.xy - 0.5 * u.viewport) / u.scale;
    let tilt = mat2x2f(u.rotation, vec2f(-u.rotation.y, u.rotation.x));
    let p = tilt * v + vec2f(0, u.canvas.y * 0.5);
    let x = p.x;
    let y = p.y;
    let grain = hash(pixel.xy) - .5;
    let aa = .68 / u.scale;
    let edge = body(p);
    let seam = y - 813. + 13. * sq(x / 263.);
    let cap = box(vec2f(x, seam - 68.), vec2f(259., 68.), 16.);
    var color = vec3f(0.);
    if min(edge, cap) > -aa {
        let shadow = min(body(p - vec2f(34, 32)), box(vec2f(x - 34., seam - 96.), vec2f(260., 68.), 18.));
        color = sand(p);
        color *= mix(vec3f(.57, .53, .52), vec3f(1.), smoothstep(-19., 26., shadow));
        color *= 1. - .24 * glow(min(edge, cap), 13.);
    }
    if edge < aa {
        color = mix(color, surface(p, edge, seam, aa), 1. - smoothstep(-aa, aa, edge));
    }
    if cap < aa {
        let lid = cap_color(x, seam, cap, noise(p * 1.16) - .5);
        color = mix(color, lid, 1. - smoothstep(-aa, aa, cap));
    }
    color = clamp(color + grain * .035, vec3f(0.), vec3f(1.));
    if u.linear_output > .5 { color = select(color / 12.92, pow((color + .055) / 1.055, vec3f(2.4)), color > vec3f(.04045)); }
    return vec4f(color, 1.);
}
