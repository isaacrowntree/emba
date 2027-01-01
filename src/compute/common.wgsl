// What every program shares. Each sum has its Rust twin of the same name in `backdrop` (map, skin, matte) or
// `rawdev::adobe`, and follows it line by line.
@group(0) @binding(0) var<uniform> k: Numbers;
@group(0) @binding(1) var<storage, read> px: array<f32>;
@group(0) @binding(2) var<storage, read> maps: array<f32>;
@group(0) @binding(3) var<storage, read> map_of: array<vec4<u32>>;
@group(0) @binding(4) var<storage, read> profile: array<f32>;
@group(0) @binding(5) var<storage, read_write> out: array<f32>;
@group(0) @binding(6) var<storage, read_write> tally: array<atomic<u32>, 4>;
@group(0) @binding(7) var<storage, read_write> tmp: array<f32>;

// In `px` and `tmp` a strip has its margins: pixel `i` of its answer is `i + k.above * k.w` there.
/// A Gaussian's weight `i` off its middle, as `Map::blur` has it (reaching `reach(s)`).
fn bell(i: i32, s: f32) -> f32 {
  let d = f32(i) / max(s, 1e-3);
  return exp(-0.5 * d * d);
}
fn reach(s: f32) -> i32 { return i32(ceil(max(s, 1e-3) * 3.0)); }
/// Row `y` of the strip with its margins, held at the picture's own edges.
fn row(y: i32) -> u32 { return u32(clamp(y, 0, i32(k.all / k.w) - 1)); }
fn column(x: i32) -> u32 { return u32(clamp(x, 0, i32(k.w) - 1)); }

fn ss(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
fn max3(p: vec3<f32>) -> f32 { return max(p.x, max(p.y, p.z)); }
fn min3(p: vec3<f32>) -> f32 { return min(p.x, min(p.y, p.z)); }
fn luma(p: vec3<f32>) -> f32 { return 0.3 * p.x + 0.6 * p.y + 0.1 * p.z; }
fn root(p: vec3<f32>) -> vec3<f32> { return sqrt(max(p, vec3(0.0))); }
fn rem(a: f32, b: f32) -> f32 { return a - b * floor(a / b); }

struct Spot { a: u32, b: u32, c: u32, d: u32, fx: f32, fy: f32 }
fn spot(n: u32, u: f32, v: f32) -> Spot {
  let m = map_of[n];
  let x = clamp(u * f32(m.x) - 0.5, 0.0, f32(m.x) - 1.0);
  let y = clamp(v * f32(m.y) - 0.5, 0.0, f32(m.y) - 1.0);
  let x0 = u32(x);
  let y0 = u32(y);
  let x1 = min(x0 + 1u, m.x - 1u);
  let y1 = min(y0 + 1u, m.y - 1u);
  let r0 = (y0 - m.z) * m.x;
  let r1 = (y1 - m.z) * m.x;
  return Spot(r0 + x0, r0 + x1, r1 + x0, r1 + x1, x - f32(x0), y - f32(y0));
}
fn at1(n: u32, u: f32, v: f32) -> f32 {
  let s = spot(n, u, v);
  let o = map_of[n].w;
  return (maps[o + s.a] * (1.0 - s.fx) + maps[o + s.b] * s.fx) * (1.0 - s.fy) + (maps[o + s.c] * (1.0 - s.fx) + maps[o + s.d] * s.fx) * s.fy;
}
fn three(i: u32) -> vec3<f32> { return vec3(maps[i], maps[i + 1u], maps[i + 2u]); }
fn at3(n: u32, u: f32, v: f32) -> vec3<f32> {
  let s = spot(n, u, v);
  let o = map_of[n].w;
  return (three(o + 3u * s.a) * (1.0 - s.fx) + three(o + 3u * s.b) * s.fx) * (1.0 - s.fy)
    + (three(o + 3u * s.c) * (1.0 - s.fx) + three(o + 3u * s.d) * s.fx) * s.fy;
}

// The camera profile.
fn times(o: u32, p: vec3<f32>) -> vec3<f32> {
  return vec3(
    profile[o] * p.x + profile[o + 1u] * p.y + profile[o + 2u] * p.z,
    profile[o + 3u] * p.x + profile[o + 4u] * p.y + profile[o + 5u] * p.z,
    profile[o + 6u] * p.x + profile[o + 7u] * p.y + profile[o + 8u] * p.z);
}
fn through(table: u32, given: vec3<f32>) -> vec3<f32> {
  let o = 24u + 5u * table;
  let start = u32(profile[o]);
  let nh = u32(profile[o + 1u]);
  let ns = u32(profile[o + 2u]);
  let nv = u32(profile[o + 3u]);
  let p = max(given, vec3(0.0));
  let v = max3(p);
  let d = v - min3(p);
  if (v <= 0.0) { return p; }
  var h = 0.0;
  if (d > 0.0) {
    if (v == p.x) { h = rem((p.y - p.z) / d, 6.0); }
    else if (v == p.y) { h = 2.0 + (p.z - p.x) / d; }
    else { h = 4.0 + (p.x - p.y) / d; }
  }
  let s = d / v;
  let hf = h * f32(nh) / 6.0;
  let h0 = u32(hf) % nh;
  let fh = hf - floor(hf);
  let sf = clamp(s, 0.0, 1.0) * f32(ns - 1u);
  let s0 = min(u32(sf), max(ns, 2u) - 2u);
  let fs = sf - f32(s0);
  var axis = v;
  if (profile[o + 4u] > 0.5) {
    if (v <= 0.0031308) { axis = v * 12.92; } else { axis = 1.055 * pow(min(v, 1.0), 1.0 / 2.4) - 0.055; }
  }
  let vf = clamp(axis, 0.0, 1.0) * f32(nv - 1u);
  let v0 = min(u32(vf), max(nv, 2u) - 2u);
  let fv = vf - f32(v0);
  var q = vec3(0.0);
  for (var i = 0u; i < 8u; i++) {
    let a = i >> 2u;
    let b = (i >> 1u) & 1u;
    let c = i & 1u;
    let w = select(1.0 - fv, fv, a == 1u) * select(1.0 - fh, fh, b == 1u) * select(1.0 - fs, fs, c == 1u);
    if (w > 0.0) {
      let e = start + 3u * ((((v0 + a) * nh + (h0 + b) % nh)) * ns + s0 + c);
      q += w * vec3(profile[e], profile[e + 1u], profile[e + 2u]);
    }
  }
  let h2 = rem(h + q.x / 60.0, 6.0);
  let s2 = min(s * q.y, 1.0);
  var v2 = v;
  if (v <= 1.0) { v2 = min(v * q.z, 1.0); }
  let n = vec3(5.0, 3.0, 1.0) + h2;
  let m = n - 6.0 * floor(n / 6.0);
  return v2 * (1.0 - s2 * clamp(min(m, 4.0 - m), vec3(0.0), vec3(1.0)));
}
fn curve(v: f32) -> f32 {
  let n = u32(profile[21]);
  let o = 24u + 5u * u32(profile[19]);
  let f = sqrt(v) * f32(n - 1u);
  let i = min(u32(f), n - 2u);
  let a = profile[o + i];
  return a + (profile[o + i + 1u] - a) * (f - f32(i));
}
/// How the profile draws linear light: to display sRGB.
fn look(given: vec3<f32>) -> vec3<f32> {
  var p = times(0u, min(given, vec3(1.0)));
  let tables = u32(profile[19]);
  let before = u32(profile[20]);
  for (var t = 0u; t < tables; t++) {
    if (t == before) { p *= profile[18]; }
    p = through(t, p);
  }
  if (before >= tables) { p *= profile[18]; }
  p = clamp(p, vec3(0.0), vec3(1.0));
  let lo = min3(p);
  let hi = max3(p);
  let a = curve(lo);
  let b = curve(hi);
  var q = vec3(b);
  if (hi - lo >= 1e-9) { q = a + (b - a) * (p - lo) / (hi - lo); }
  let v = clamp(times(9u, q), vec3(0.0), vec3(1.0));
  return select(1.055 * pow(v, vec3(1.0 / 2.4)) - 0.055, v * 12.92, v <= vec3(0.0031308));
}

// Colour (L*a*b*, D65).
fn lab(p: vec3<f32>) -> vec3<f32> {
  let l = select(pow(max((p + 0.055) / 1.055, vec3(0.0)), vec3(2.4)), p / 12.92, p <= vec3(0.04045));
  let t = vec3(
    (0.412453 * l.x + 0.35758 * l.y + 0.180423 * l.z) / 0.950456,
    0.212671 * l.x + 0.71516 * l.y + 0.072169 * l.z,
    (0.019334 * l.x + 0.119193 * l.y + 0.950227 * l.z) / 1.088754);
  let f = select(7.787 * t + 16.0 / 116.0, pow(max(t, vec3(1e-9)), vec3(1.0 / 3.0)), t > vec3(0.008856));
  return vec3(116.0 * f.y - 16.0, 500.0 * (f.x - f.y), 200.0 * (f.y - f.z));
}
fn unlab_one(t: f32) -> f32 {
  if (t > 0.206893) { return t * t * t; }
  return (t - 16.0 / 116.0) / 7.787;
}
fn unlab(p: vec3<f32>) -> vec3<f32> {
  let fy = (p.x + 16.0) / 116.0;
  let x = unlab_one(fy + p.y / 500.0) * 0.950456;
  let y = unlab_one(fy);
  let z = unlab_one(fy - p.z / 200.0) * 1.088754;
  let v = clamp(vec3(
    3.240479 * x - 1.53715 * y - 0.498535 * z,
    -0.969256 * x + 1.875991 * y + 0.041556 * z,
    0.055648 * x - 0.204043 * y + 1.057311 * z), vec3(0.0), vec3(1.0));
  return select(1.055 * pow(v, vec3(1.0 / 2.4)) - 0.055, v * 12.92, v <= vec3(0.0031308));
}
fn polar(p: vec3<f32>) -> vec2<f32> {
  if (p.y == 0.0 && p.z == 0.0) { return vec2(0.0); }
  return vec2(length(p.yz), degrees(atan2(p.z, p.y)));
}
fn skin_like(p: vec3<f32>) -> f32 {
  let q = polar(p);
  return ss(25.0, 40.0, q.y) * (1.0 - ss(78.0, 90.0, q.y)) * ss(8.0, 16.0, q.x) * (1.0 - ss(52.0, 66.0, q.x)) * ss(8.0, 18.0, p.x);
}

// Whose a pixel is.
struct Likeness { s: vec3<f32>, n2: f32 }
fn backdrop_likeness(b: vec3<f32>, f: vec3<f32>) -> Likeness {
  let s = 1.0 / (root(max(b, f)) * 0.5 + 0.02);
  let d = (f - b) * s;
  return Likeness(s, dot(d, d));
}
fn from_shade(p: vec3<f32>, b: vec3<f32>) -> f32 {
  if (min3(b) >= 0.6 * max3(b)) { return 1.0; }
  let t = clamp(dot(p, b) / max(dot(b, b), 1e-9), 0.45, 1.7);
  return max3(abs(root(p) - root(b * t)));
}
fn off_shade(p: vec3<f32>, b: vec3<f32>) -> f32 {
  return max3(abs(root(p) - root(b * (luma(p) / max(luma(b), 1e-5)))));
}
fn shaded(p: vec3<f32>, b: vec3<f32>) -> f32 {
  let t = luma(p) / max(luma(b), 1e-5);
  return (1.0 - ss(0.02, 0.05, off_shade(p, b))) * (1.0 - ss(0.85, 0.97, t)) * ss(0.12, 0.25, t);
}
fn from_mix(p: vec3<f32>, b: vec3<f32>, f: vec3<f32>) -> f32 {
  let l = backdrop_likeness(b, f);
  let t = clamp(dot((p - b) * (f - b), l.s * l.s) / max(l.n2, 1e-6), 0.0, 1.0);
  return max3(abs(root(p) - root(b + (f - b) * t)));
}
fn side_of(p: vec3<f32>, b: vec3<f32>, near: vec3<f32>, hair: vec3<f32>) -> vec3<f32> {
  let darker = luma(p) < 0.85 * min(luma(b), luma(near));
  if (darker && from_mix(p, b, hair) + 0.02 < from_mix(p, b, near)) { return hair; }
  return near;
}
fn alone(p: vec3<f32>, b: vec3<f32>, f: vec3<f32>) -> f32 {
  return ss(0.02, 0.05, min(from_mix(p, b, f), from_shade(p, b)));
}

struct Mine { p: vec3<f32>, a: f32 }
fn persons_part(was: vec3<f32>, b: vec3<f32>, share: f32, edge: f32, own: vec3<f32>, hair: vec3<f32>, at_low: f32, white: bool) -> Mine {
  var a = share;
  var mine = was - (1.0 - a) * b;
  var rim = 1.0 - ss(0.9, 0.99, max(a, edge));
  if (rim > 0.0 && a > 0.0) {
    let f = side_of(was, b, own, hair);
    rim *= ss(0.004, 0.03, backdrop_likeness(b, f).n2);
    let from_b = max3(abs(root(was) - root(b)));
    rim *= ss(0.012, 0.03, from_b);
    let coloured = 1.0 - ss(0.5, 0.6, min3(b) / max(max3(b), 1e-5));
    let told = select(coloured, 1.0, white);
    let mixed = from_mix(was, b, f);
    let tinted = off_shade(was, b);
    let other = told * ss(0.04, 0.07, mixed) * ss(0.045, 0.07, tinted);
    let part = max(from_b, 1e-4);
    let tip = select(0.0, ss(0.007, 0.013, mixed) * ss(0.1, 0.16, mixed / part) * ss(0.25, 0.38, tinted / part), white);
    rim *= 1.0 - max(other, tip);
    let least = 1.0 - min(1.0, min3(max(was, vec3(0.0)) / max(b, vec3(1e-5))));
    if (white && least > a) {
      a += (least - a) * max(other, tip);
      mine = was - (1.0 - a) * b;
    }
    let all = luma(max(mine, vec3(0.0))) / max(luma(f * a), 1e-5);
    let smooth_skin = skin_like(lab(look(f)));
    let low = at_low * (1.0 - ss(0.2, 0.4, luma(f) / max(luma(b), 1e-5)));
    let on_floor = at_low * ss(0.25, 0.7, luma(b) / max(luma(f), 1e-5));
    let fair = max(smooth_skin, coloured * ss(0.25, 0.4, luma(f) / max(luma(b), 1e-5)));
    let touching = 1.0 - ss(0.6, 0.85, luma(was) / max(min(luma(b), luma(f)), 1e-5));
    var t = clamp(all, 0.02 + 0.75 * fair * on_floor * (1.0 - touching), 3.0 - 1.85 * max(smooth_skin, 0.9 * low));
    if (white && all > t && luma(b) > 1.3 * luma(f)) {
      a = max(a - rim * (all - t) * luma(f) * a / (luma(b) - luma(f)), 0.0);
    }
    if (coloured > 0.5) { t = min(t, luma(was) / max(luma(f) * a, 1e-5)); }
    mine += (a * f * t - mine) * rim;
  }
  return Mine(mine, a);
}
