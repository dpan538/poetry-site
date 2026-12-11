use super::*;
pub(super) fn court(p: &mut Art) {
    p.all(|x, y, _| {
        let clouds = 0.58 * noise(x * 0.007, y * 0.016)
            + 0.22 * noise(x * 0.023, y * 0.031)
            + 0.20 * noise(x * 0.048, y * 0.06);
        mix(
            grad(0x3c9acc, 0xffe6c1, y / 648.),
            c(0xfff9da),
            ease(0.42, 0.71, clouds),
        )
    });
    p.glow(666., 242., 240., 220., 0xffefa0, 0.65);
    for side in [0., 1.] {
        let a = |i: f32, j: f32| {
            let v = 1. / (1. + j * 0.064);
            let x = 510. - v * 540.;
            (if side == 0. { x } else { 1020. - x }, 300. + i * v)
        };
        let wall = if side == 0. { 0x9b513c } else { 0x5d3633 };
        p.poly(
            &[a(-655., 0.), a(655., 0.), a(655., 10.), a(-655., 10.)],
            wall,
        );
        for j in 0..10 {
            let h = j as f32;
            for i in -17..18 {
                let u = i as f32 * 31.;
                p.veil(
                    &[a(u, h), a(u + 29., h), a(u + 29., h + 0.96), a(u, h + 0.96)],
                    if rnd(i + j) > 0.5 { 0xffb475 } else { 0x3e1a1f },
                    0.12,
                )
            }
            if j % 3 != 0 {
                continue;
            }
            for i in -3..3 {
                let u = i as f32 * 177. + 39.;
                p.poly(
                    &[a(u, h), a(u + 85., h), a(u + 85., h + 2.35), a(u, h + 2.35)],
                    0x241d29,
                );
                p.poly(
                    &[
                        a(u + 6., h + 0.18),
                        a(u + 77., h + 0.18),
                        a(u + 77., h + 2.12),
                        a(u + 6., h + 2.12),
                    ],
                    if (i + j) % 3 == 0 { 0xcda27a } else { 0x314354 },
                );
                p.line(a(u + 44., h), a(u + 44., h + 2.3), 4., 0x30232b);
                p.line(a(u, h + 1.25), a(u + 82., h + 1.25), 3.7, 0x211d2b);
                p.line(a(u - 8., h + 2.4), a(u + 93., h + 2.4), 7., 0xe9a062)
            }
        }
        for h in [9.4, 9.85, 10.3] {
            p.line(
                a(-510., h),
                a(510., h),
                10.,
                if h > 10. { 0xe59963 } else { 0x39212a },
            )
        }
    }
    for i in 0..100 {
        let x = i as f32 * 10.2;
        p.line((x, line_y(x)), (x + 10.2, line_y(x + 10.2)), 4.8, 0x382e2b);
        p.stroke(
            (x, line_y(x) - 1.),
            (x + 10.2, line_y(x + 10.2) - 1.),
            1.3,
            0xe9bc81,
            0.85,
        )
    }
    grain(p, 0.14)
}
fn pull(v: f32, t: f32) -> f32 {
    let mut sum = 0.;
    for k in 0..5 {
        let n = k as f32;
        let u = 4.83 + n * 1.87;
        sum += ease(u, u + 1.05, t) * ease(0.31, 0.02, (v - n * 0.25).max(0.)) * (1. - sum)
    }
    sum
}
fn line_y(x: f32) -> f32 {
    22. + 43. * (x * PI / 1020.).sin() - x * 0.009
}
const NX: usize = 104;
const NY: usize = 56;
const WIDTH: f32 = 836.;
const HEIGHT: f32 = 467.;
const PEGS: [usize; 5] = [0, 23, 53, 79, NX];
#[derive(Clone, Copy, Default)]
struct Node {
    x: f32,
    y: f32,
    z: f32,
    light: f32,
}
struct Blanket {
    nodes: Vec<Node>,
}
impl Blanket {
    fn new(t: f32) -> Self {
        let mut nodes = vec![Node::default(); (NX + 1) * (NY + 1)];
        let rise = HEIGHT / NY as f32;
        // The chord of each span meets the line at both pegs; the wet hem
        // hangs in a shallow scallop between them.
        for i in 0..=NX {
            let u = i as f32 / NX as f32;
            let pair = PEGS.windows(2).find(|a| i <= a[1]).unwrap();
            let f = (i - pair[0]) as f32 / (pair[1] - pair[0]) as f32;
            let sag = (f * PI).sin().max(0.);
            let top = 99. + u * 822.;
            nodes[i] = Node {
                x: top,
                y: line_y(top) + sag * (14. + 3. * (t * 1.6 - u * 3.).sin()),
                z: sag * 5.,
                light: 0.,
            };
            let mut last = nodes[i];
            for j in 1..=NY {
                let v = j as f32 / NY as f32;
                // A gust takes time to reach the lower edge. Keep each strip's
                // arc length constant by shortening its projection when it bows.
                let a = t * 1.36 - u * 4.8 - v * 1.71;
                let b = t * 2.17 - u * 9.3 - v * 3.46;
                let gust = 0.48 + 0.42 * a.sin() + 0.16 * b.sin();
                let fold = u * TAU * 5.4 + 1.35 * (u * 16. + 0.8).sin() + v * 0.83 * a.cos();
                let depth = v * (112. * gust + 29. * (b + 1.2).sin())
                    + v.sqrt() * (14. * fold.sin() + 7. * (u * 78. + v * 3. + a * 0.51).cos())
                    + sag * (5. + 11. * v) * (1. - v);
                let x = top
                    + v * (44. * a.sin() + 22. * (a * 1.43).cos() + 68. * (0.5 - u))
                    + v * v * (14. * b.cos() + 10. * (u * 16. + t * 1.55).cos());
                let dz = (depth - last.z).clamp(-rise * 0.81, rise * 0.81);
                let dx = x - last.x;
                let dy = (rise * rise - dx * dx - dz * dz).max(0.).sqrt();
                let pt = Node {
                    x,
                    y: last.y + dy,
                    z: last.z + dz,
                    light: 0.,
                };
                nodes[j * (NX + 1) + i] = pt;
                last = pt
            }
        }
        for j in 0..=NY {
            for i in 0..=NX {
                let k = j * (NX + 1) + i;
                let a = nodes[k - if i > 0 { 1 } else { 0 }];
                let b = nodes[k + if i < NX { 1 } else { 0 }];
                let dx = (b.z - a.z) / (b.x - a.x).max(1.);
                let dy = if j == 0 {
                    0.
                } else {
                    (nodes[k].z - nodes[k - NX - 1].z) / rise
                };
                nodes[k].light = 0.5
                    + (0.33 * dx - 0.2 * dy) / (1. + dx * dx + dy * dy).sqrt()
                    + 0.09 * (nodes[k].z / 80.).tanh()
            }
        }
        Self { nodes }
    }
    fn at(&self, u: f32, v: f32) -> Pt {
        let a = (u / WIDTH * NX as f32).clamp(0., NX as f32 - 0.0001);
        let b = (v / HEIGHT * NY as f32).clamp(0., NY as f32 - 0.0001);
        let k = b as usize * (NX + 1) + a as usize;
        let f = |i: usize| {
            let p = self.nodes[i];
            let q = self.nodes[i + 1];
            (lerp(p.x, q.x, a.fract()), lerp(p.y, q.y, a.fract()))
        };
        let (x, y) = f(k);
        let (r, h) = f(k + NX + 1);
        (lerp(x, r, b.fract()), lerp(y, h, b.fract()))
    }
}
fn tear(u: f32, t: f32) -> (f32, f32) {
    let f = ((u - 123.) / 588.).clamp(0., 1.);
    let q = pull(f, t);
    let centre = 337. - 198. * f + 19. * (f * 9.4).sin() + 11. * (noise(u * 0.051, 4.) - 0.5);
    let radius = (f * PI).sin().max(0.).powf(0.72) * (1. - q) * (58. + 8. * (f * 16.).cos());
    (centre, radius)
}
pub(super) fn sew(p: &mut Art, _: &Art, t: f32) {
    let cloth = Blanket::new(t);
    let cut: Vec<_> = (0..=WIDTH as usize).map(|i| tear(i as f32, t)).collect();
    // Rasterise the drape in material coordinates. The holes, hems, nap and
    // red thread are attached to the same surface, including during gusts.
    for j in 0..NY {
        for i in 0..NX {
            let idx = j * (NX + 1) + i;
            let a = cloth.nodes[idx];
            let b = cloth.nodes[idx + 1];
            let d = cloth.nodes[idx + NX + 1];
            let e = cloth.nodes[idx + NX + 2];
            let u0 = i as f32;
            let v0 = j as f32;
            for (a, b, d, flip) in [(a, b, d, false), (e, d, b, true)] {
                let det = (b.x - a.x) * (d.y - a.y) - (b.y - a.y) * (d.x - a.x);
                if det.abs() < 0.0001 {
                    continue;
                }
                p.area(
                    a.x.min(b.x).min(d.x),
                    a.y.min(b.y).min(d.y),
                    a.x.max(b.x).max(d.x),
                    a.y.max(b.y).max(d.y),
                    |x, y, bg| {
                        let r = ((x - a.x) * (d.y - a.y) - (y - a.y) * (d.x - a.x)) / det;
                        let h = ((y - a.y) * (b.x - a.x) - (x - a.x) * (b.y - a.y)) / det;
                        if r < -0.00001 || h < -0.00001 || r + h > 1.00001 {
                            return bg;
                        }
                        let u = (u0 + if flip { 1. - r } else { r }) * WIDTH / NX as f32;
                        let v = (v0 + if flip { 1. - h } else { h }) * HEIGHT / NY as f32;
                        let l = a.light * (1. - r - h) + b.light * r + d.light * h;
                        let (m, w) = cut[(u as usize).min(cut.len() - 1)];
                        let beyond = (123. - u).max(u - 711.).max(0.);
                        let edge = (v - m).abs() - w;
                        let thread = hash((u * 0.73) as i32, (v * 0.71) as i32);
                        if w > 0.3 && edge + 3. * (thread - 0.5) < 0. {
                            return bg;
                        }
                        let hem = u.min(v).min(WIDTH - u).min(HEIGHT - v);
                        let rib = 0.04 * (v * 0.94).cos()
                            + 0.034 * (u * 0.69).sin()
                            + 0.13 * (thread - 0.5);
                        let dist = edge.hypot(beyond);
                        let collar = ease(90., 0., dist);
                        let n =
                            l + rib + 0.11 * collar * (u * 0.19 + v * 0.035).sin() + 0.09 * collar;
                        let mut blue = grad(0x101c41, 0x478ecd, n);
                        if hem < 14. {
                            blue = mul(blue, 0.64 + 0.63 * ease(2., 0., (hem - 11.).abs()));
                        }
                        if hem < 24. && hem > 18. && (u + v).rem_euclid(10.) < 5. {
                            blue = mul(blue, 1.3)
                        }
                        let seam = mix(blue, c(0x7d263b), ease(3., 0., dist) * ease(5., 0., w));
                        mix(
                            seam,
                            c(0xd6f3ef),
                            ease(5., 0., dist) * ease(0.5, 8., w) * 0.79,
                        )
                    },
                )
            }
        }
    }
    for i in 0..19 {
        let u = 130. + i as f32 * 31.;
        let (m, r) = tear(u, t);
        let (n, w) = tear(u + 13., t);
        let a = cloth.at(u, m - r - 9.);
        let b = cloth.at(u + 13., n + w + 9.);
        for (x, y) in [a, b] {
            p.oval(x, y, 4.7, 3.8, 0x07132d);
            p.arc(x, y, 4.7, 3.8, 0.1, PI, 1.45, 0x8cbbbd)
        }
        let ctrl = (
            (a.0 + b.0) * 0.5 + (r + w) * 0.066,
            (a.1 + b.1) * 0.5 + (r + w) * 0.13,
        );
        p.curve(a, ctrl, b, 5.4, 0x91213a);
        p.curve((a.0 - 1., a.1), ctrl, (b.0 - 1., b.1), 2.5, 0xff6452);
        if r > 2. {
            for j in 0..8 {
                let x = u + j as f32 * 3.8;
                let (y, d) = tear(x, t);
                let s = if j % 2 == 0 { 1. } else { -1. };
                p.stroke(
                    cloth.at(x, y + s * d),
                    cloth.at(x + rnd(i + j) * 4., y + s * d * 0.89),
                    1.2,
                    0xf3ecd1,
                    0.86,
                )
            }
        }
    }
    for i in PEGS {
        let a = cloth.nodes[i];
        let (x, y) = (a.x, a.y);
        p.line((x - 3., y - 17.), (x + 4., y + 24.), 11., 0x482b22);
        p.line((x - 5., y - 17.), (x + 2., y + 24.), 7., 0xd7a36d);
        p.line((x - 8., y - 15.), (x - 3., y + 23.), 2.3, 0xffdda1);
        p.oval(x, y + 3., 4., 4., 0x453533);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_top_and_inextensible_warp() {
        let step = HEIGHT / NY as f32;
        for frame in 0..=96 {
            let m = Blanket::new(frame as f32 / 6.);
            for i in PEGS {
                let p = m.nodes[i];
                assert!((p.y - line_y(p.x)).abs() < 0.001);
                assert!((p.x - (99. + 822. * i as f32 / NX as f32)).abs() < 0.001)
            }
            for k in NX + 1..m.nodes.len() {
                let a = m.nodes[k - NX - 1];
                let b = m.nodes[k];
                let length = (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z);
                assert!((length - step).abs() < 0.002 && b.y > a.y);
                if k % (NX + 1) > 0 {
                    assert!(b.x > m.nodes[k - 1].x)
                }
            }
        }
    }
}
