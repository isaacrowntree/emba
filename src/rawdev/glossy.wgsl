// The studio finish on each pixel: the card's twin of the sums in `glossy::finish`, which say why.
// px: the photo's light (3), the person's share. tmp: that share and the brightest channel, blurred across.
const BACK = 0u;
const SET = 1u;
const OWN = 2u;
const HAIR = 3u;
const EV = 4u;
const SHADE = 5u;
const GROUND = 6u;
const SKIN = 7u;
const TEETH_AT = 8u;
const LIPS_AT = 9u;
const EYES_AT = 10u;
const FACE = 11u;
const FLOOR_LIT = 12u;
const CLOTH = 13u;
const CUT = 14u;

fn bend(x: f32) -> f32 { return 4.0 * x * (1.0 - x); }

@compute @workgroup_size(64)
fn across(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = id.x;
  if (i >= k.all) { return; }
  let x = i32(i % k.w);
  let y = i - u32(x);
  var sum = vec2(0.0);
  var n = vec2(0.0);
  let r = vec2(reach(k.edge_blur), reach(k.most_blur));
  for (var d = -max(r.x, r.y); d <= max(r.x, r.y); d++) {
    let j = 4u * (y + column(x + d));
    let b = vec2(select(0.0, bell(d, k.edge_blur), abs(d) <= r.x), select(0.0, bell(d, k.most_blur), abs(d) <= r.y));
    sum += b * vec2(px[j + 3u], max(px[j], max(px[j + 1u], px[j + 2u])));
    n += b;
  }
  tmp[2u * i] = sum.x / n.x;
  tmp[2u * i + 1u] = sum.y / n.y;
}
/// The share just round a pixel, and the brightest channel.
fn round_it(i: u32) -> vec2<f32> {
  let x = i % k.w;
  let y = i32(i / k.w);
  var sum = vec2(0.0);
  var n = vec2(0.0);
  let r = vec2(reach(k.edge_blur), reach(k.most_blur));
  for (var d = -max(r.x, r.y); d <= max(r.x, r.y); d++) {
    let j = 2u * (row(y + d) * k.w + x);
    let b = vec2(select(0.0, bell(d, k.edge_blur), abs(d) <= r.x), select(0.0, bell(d, k.most_blur), abs(d) <= r.y));
    sum += b * vec2(tmp[j], tmp[j + 1u]);
    n += b;
  }
  return sum / n;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = id.x;
  if (i >= k.count) { return; }
  let at = i + k.above * k.w;
  let was = vec3(px[4u * at], px[4u * at + 1u], px[4u * at + 2u]);
  let about = round_it(at);
  let edge = about.x;
  let u = (f32(i % k.w) + 0.5) / f32(k.w);
  let t = (f32(k.top + i / k.w) + 0.5) / f32(k.h);
  let vivid = k.vivid > 0.5;
  let left = at1(SHADE, u, t);
  let plain = at3(BACK, u, t);
  let b = plain * left;
  let c0 = at3(SET, u, t) * min(left / at1(GROUND, u, t), 1.0);
  let ev = at1(EV, u, t);
  let top = about.y * exp2(ev);
  let rolled = select(top, 1.0 - 0.5 * exp(-(top - 0.5) / 0.5), top > 0.5);
  let gain = exp2(ev) * max(rolled, 1e-5) / max(top, 1e-5);
  let own = at3(OWN, u, t);
  let hair = at3(HAIR, u, t);
  let low = ss(0.82, 0.88, (t - k.cut_top) / max(k.cut_tall, 1e-3));
  let part = persons_part(was, b, px[4u * at + 3u], edge, own, hair, low, k.white > 0.5);
  let mine = part.p;
  let a = part.a;
  let on = ss(0.0, 0.25, a);
  let most = 0.04 * max(luma(b), 1e-4);
  let g = mine / most;
  let grain = mine * exp(-0.5 * g * g) * k.GRAIN * luma(c0) / max(luma(b), 1e-4);
  let o = lab(look(max(grain * (1.0 - on) + mine * gain * on + (1.0 - a) * c0, vec3(0.0))));
  var l = o.x;
  var c = polar(o).x;
  var hue = polar(o).y;
  let person = ss(0.9, 1.0, a);
  let red = person * (1.0 - ss(38.0, 46.0, hue)) * ss(-5.0, 10.0, hue) * ss(42.0, 55.0, c);
  let skin = at1(SKIN, u, t);
  let s = skin * ss(0.2, 1.0, a);
  let tooth = select(0.0, at1(TEETH_AT, u, t) * ss(52.0, 66.0, l) * (1.0 - ss(20.0, 30.0, c)), l > 52.0);
  let face_soft = at1(FACE, u, t);
  hue += (k.tone_hue - hue) * 0.45 * s;
  let richer = k.richer * (1.0 + (k.BODY - 1.0) * (1.0 - face_soft));
  let much = s * (1.0 - 0.4 * face_soft) * k.ROUND;
  var turn = 7.0 * ss(56.0, 86.0, l) - 1.0;
  var fuller = 0.17 * ss(22.0, 44.0, l) * (1.0 - ss(58.0, 71.0, l));
  var paler = 0.22 * ss(66.0, 84.0, l);
  if (vivid) {
    turn = 5.0 * ss(50.0, 82.0, l) - 1.5;
    fuller = 0.0;
    paler = 0.33 * ss(56.0, 78.0, l);
  }
  hue += much * turn;
  c *= 1.0 + much * (fuller - paler);
  c *= 1.0 + (richer - 1.0 + k.WARM * (1.0 - ss(42.0, 68.0, l))) * s;
  c -= max(c - 1.4 * k.tone_strength, 0.0) * 0.5 * s;
  hue += red * clamp(33.0 - hue, 0.0, 8.0);
  c *= 1.0 + 0.1 * red;
  let lit = at1(FLOOR_LIT, u, t) * ss(0.2, 1.0, a);
  if (lit > 0.0) {
    let to = rem(k.tone_hue - 7.0 - hue + 540.0, 360.0) - 180.0;
    hue += max(to, 0.0) * 0.85 * lit;
    c -= max(c - 1.15 * k.tone_strength, 0.0) * 0.8 * lit;
  }
  let lip = at1(LIPS_AT, u, t) * (1.0 - ss(40.0, 52.0, hue)) * ss(14.0, 22.0, c);
  c *= 1.0 + k.LIPS * lip;
  c *= 1.0 + k.FULLER * at1(CLOTH, u, t) * person * (1.0 - skin);
  if (vivid) { c *= 1.0 + k.VIVID * (1.0 - ss(0.0, 0.5, a)); }
  let turned = select(0.4 * bend((l - k.pivot) / (100.0 - k.pivot)), -bend(max(l, 0.0) / k.pivot), l < k.pivot);
  l += k.CONTRAST * person * skin * (1.0 - face_soft) * turned;
  l += k.TEETH * tooth - 2.0 * red;
  c *= 1.0 - k.WHITER_TEETH * tooth;
  let eye = at1(EYES_AT, u, t);
  l += eye * (k.EYES * max(l - 30.0, 0.0) + k.EYE_LIGHT * ss(0.0, 20.0, l)) * (1.0 - ss(80.0, 100.0, l));
  c *= 1.0 - k.WHITER_EYES * eye * ss(42.0, 58.0, l) * (1.0 - ss(22.0, 34.0, c));
  if (edge < 0.999 && at1(CUT, u, t) > select(0.65, 0.95, left < 0.97) && alone(was, plain, side_of(was, plain, own, hair)) >= 1.0) {
    atomicAdd(&tally[0], 1u);
    if (distance(o, lab(look(was * gain))) > 10.0) { atomicAdd(&tally[1], 1u); }
  }
  let r = radians(hue);
  let p = 0.012 + 0.988 * unlab(vec3(l, c * cos(r), c * sin(r) * (1.0 - 0.5 * tooth)));
  out[3u * i] = p.x;
  out[3u * i + 1u] = p.y;
  out[3u * i + 2u] = p.z;
}
