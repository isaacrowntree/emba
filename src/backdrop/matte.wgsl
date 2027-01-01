// Whose each pixel is: the card's twin of `a` in `matte`, which says why.
// px: the photo's light (3). tmp: by colour alone, its strands, strands and light blurred across, strands blurred.
const FROM_IN = 0u;
const SURE = 1u;
const BACK = 2u;
const OWN = 3u;
const HAIR = 4u;
const CUT = 5u;
const GAP = 6u;
const FACE = 7u;
const N = 7u;

fn light(i: u32) -> vec3<f32> { return vec3(px[3u * i], px[3u * i + 1u], px[3u * i + 2u]); }
fn at_u(i: u32) -> f32 { return (f32(i % k.w) + 0.5) / f32(k.w); }
fn at_v(i: u32) -> f32 { return (f32(k.top - k.above + i / k.w) + 0.5) / f32(k.h); }
fn body(v: f32) -> f32 { return (v - k.cut_top) / max(k.cut_tall, 1e-3); }
/// (`FACE` is the outline's points, not a picture.)
fn on_face(u: f32, v: f32) -> bool {
  if (k.corners < 1.0) { return v < k.head; }
  let n = u32(k.corners);
  let o = map_of[FACE].w;
  var is = false;
  for (var i = 0u; i < n; i++) {
    let a = vec2(maps[o + 2u * i], maps[o + 2u * i + 1u]);
    let j = (i + 1u) % n;
    let b = vec2(maps[o + 2u * j], maps[o + 2u * j + 1u]);
    if ((a.y > v) != (b.y > v) && u < (b.x - a.x) * (v - a.y) / (b.y - a.y) + a.x) { is = !is; }
  }
  return is;
}

@compute @workgroup_size(64)
fn by_colour(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = id.x;
  if (i >= k.all) { return; }
  let u = at_u(i);
  let v = at_v(i);
  let cut = at1(CUT, u, v);
  let d = at1(FROM_IN, u, v);
  var a = 1.0;
  if (at1(SURE, u, v) < 1.0) {
    if (d > 72.0 * k.g || (d > 13.0 * k.g && body(v) > 0.4)) {
      a = 0.0;
    } else {
      let p = light(i);
      let b = at3(BACK, u, v);
      let f = side_of(p, b, at3(OWN, u, v), at3(HAIR, u, v));
      let m = cut * (1.0 - at1(GAP, u, v));
      let l = backdrop_likeness(b, f);
      let t = clamp(dot((p - b) * (f - b), l.s * l.s) / max(l.n2, 1e-6), 0.0, 1.0);
      let known = ss(0.004, 0.03, l.n2);
      a = (0.3 * ss(0.0, 1.0, t) + 0.7 * t) * known + m * (1.0 - known);
      if (m > 0.9) { a = max(a, m); }
    }
  }
  tmp[N * i] = a;
  tmp[N * i + 1u] = select(0.0, a, cut < 0.9);
}

@compute @workgroup_size(64)
fn across(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = id.x;
  if (i >= k.all) { return; }
  let x = i32(i % k.w);
  let y = i - u32(x);
  var line = vec2(0.0);
  for (var d = -reach(k.line_blur); d <= reach(k.line_blur); d++) {
    let b = bell(d, k.line_blur);
    line += b * vec2(tmp[N * (y + column(x + d)) + 1u], 1.0);
  }
  var soft = vec4(0.0);
  for (var d = -reach(k.soft_blur); d <= reach(k.soft_blur); d++) {
    soft += bell(d, k.soft_blur) * vec4(light(y + column(x + d)), 1.0);
  }
  tmp[N * i + 2u] = line.x / line.y;
  tmp[N * i + 3u] = soft.x / soft.w;
  tmp[N * i + 4u] = soft.y / soft.w;
  tmp[N * i + 5u] = soft.z / soft.w;
}

@compute @workgroup_size(64)
fn down(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = id.x;
  if (i >= k.all) { return; }
  let x = i % k.w;
  let y = i32(i / k.w);
  var line = vec2(0.0);
  for (var d = -reach(k.line_blur); d <= reach(k.line_blur); d++) {
    line += bell(d, k.line_blur) * vec2(tmp[N * (row(y + d) * k.w + x) + 2u], 1.0);
  }
  tmp[N * i + 6u] = line.x / line.y;
}

fn dimmed(p: vec3<f32>, b: vec3<f32>) -> f32 {
  return (1.0 - ss(0.02, 0.05, off_shade(p, b))) * (1.0 - ss(0.85, 0.97, luma(p) / max(luma(b), 1e-5)));
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  if (id.x >= k.count) { return; }
  let i = id.x + k.above * k.w;
  let g = k.g;
  let u = at_u(i);
  let v = at_v(i);
  let x = i32(i % k.w);
  let y = i32(i / k.w);
  let raw = tmp[N * i];
  let cut = at1(CUT, u, v);
  let m = cut * (1.0 - at1(GAP, u, v));
  let b = at3(BACK, u, v);
  let f = at3(OWN, u, v);
  let low = body(v);
  var s4 = vec4(0.0);
  for (var d = -reach(k.soft_blur); d <= reach(k.soft_blur); d++) {
    let j = N * (row(y + d) * k.w + u32(x));
    s4 += bell(d, k.soft_blur) * vec4(tmp[j + 3u], tmp[j + 4u], tmp[j + 5u], 1.0);
  }
  let soft = s4.xyz / s4.w;
  var lying = ss(0.45, 0.5, low) * ss(0.12, 0.2, off_shade(f, b) / sqrt(max(luma(f), 1e-5))) * (1.0 - ss(0.9, 1.0, m));
  if (lying > 0.0) { lying *= dimmed(soft, b); }
  let whole = raw >= 1.0 && lying < 0.02;
  if (whole && (low < 0.82 || at1(SURE, u, v) >= 1.0)) {
    out[id.x] = 1.0;
    return;
  }
  let gone = ss(4.0 * g, 14.0 * g, at1(FROM_IN, u, v));
  var line = 0.0;
  for (var d = 0; d < 9; d++) {
    line = max(line, tmp[N * (row(y + d / 3 - 1) * k.w + column(x + d % 3 - 1)) + 6u]);
  }
  let strand = raw * ss(0.06, 0.16, line) * ss(0.07, 0.2, raw) * (1.0 - ss(0.3, 0.4, low));
  var a = ss(0.03, 0.12, raw) * raw * (1.0 - gone) + strand * gone;
  a = max(a, ss(0.4, 0.65, m) * alone(soft, b, side_of(soft, b, f, at3(HAIR, u, v))));
  let dark = 1.0 - ss(0.16, 0.26, max3(b));
  let off = max3(abs(root(soft) - root(b)));
  let bright = luma(f) / max(luma(b), 1e-5);
  let fair_face = ss(0.25, 0.5, bright);
  let face = on_face(u, v);
  a = max(a, dark * max(ss(0.35, 0.65, m) * ss(0.02, 0.05, off), ss(0.5, 0.8, m)));
  if (face) {
    a = max(a, fair_face * ss(0.1, 0.45, m) * ss(0.04, 0.12, off));
    a = min(a, 1.0 - fair_face * (1.0 - ss(0.04, 0.3, m)));
  }
  if (whole) { a = 1.0; }
  var side = clamp((m - 0.08) / 0.84, 0.0, 1.0);
  a += (min(a, side) - a) * max(lying, ss(0.82, 0.88, low) * shaded(soft, b));
  let own_off = off_shade(f, b);
  let here = off_shade(soft, b);
  let vivid = select(1.0 - ss(0.5, 0.6, min3(b) / max(max3(b), 1e-5)), 0.0, face);
  let fair = vivid * ss(0.022, 0.032, own_off) * ss(0.25, 0.4, bright);
  let dim = 0.01 * (1.0 - ss(0.62, 0.85, luma(soft) / max(luma(b), 1e-5)));
  var told_by = clamp((here - 0.012 - dim) / max(min(own_off, 0.05) - 0.016, 0.01), 0.0, 1.0);
  told_by = max(told_by * ss(0.0, 0.1, m), ss(0.75, 0.98, m));
  side += (told_by - side) * fair;
  let told = ss(0.4, 0.85, m) * max(alone(soft, b, f), ss(0.03, 0.06, here));
  a += (side - a) * ss(0.84, 0.9, low) * (1.0 - told * (1.0 - fair));
  let most = ss(0.02, 0.5, cut);
  a += (min(a, most) - a) * vivid * ss(0.4, 0.5, low);
  out[id.x] = max(a, vivid * most * ss(0.045, 0.065, here));
}
