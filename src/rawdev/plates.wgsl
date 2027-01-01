// What the finished edges are measured by, in L*a*b*: the finish, the photo, the clean backdrop and the photo's.
// px: the finish and the photo, both drawn (3 each). The twin is in `glossy::finish`.
fn plate(n: u32, u: f32, v: f32, lift: bool) -> vec3<f32> {
  let q = lab(look(at3(n, u, v)));
  let p = unlab(vec3(q.x, q.yz * select(1.0, 1.0 + k.more, lift)));
  return lab(select(p, 0.012 + 0.988 * p, lift));
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let i = id.x;
  if (i >= k.count) { return; }
  let u = (f32(i % k.w) + 0.5) / f32(k.w);
  let v = (f32(k.top + i / k.w) + 0.5) / f32(k.h);
  let j = 6u * i;
  let all = array<vec3<f32>, 4>(
    lab(vec3(px[j], px[j + 1u], px[j + 2u])), lab(vec3(px[j + 3u], px[j + 4u], px[j + 5u])),
    plate(0u, u, v, true), plate(1u, u, v, false));
  for (var n = 0u; n < 4u; n++) {
    let o = 3u * (4u * i + n);
    out[o] = all[n].x;
    out[o + 1u] = all[n].y;
    out[o + 2u] = all[n].z;
  }
}
