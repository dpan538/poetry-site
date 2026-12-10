//! A crumpled sheet on a rug. Axial and diagonal links preserve paper area,
//! longer links resist folding. Poses are cached so seeks reproduce the same fall.
use super::{ink::*, stage::V};
pub const W: usize = 19;
pub const H: usize = 13;
pub const N: usize = W * H;
pub const PIN: usize = 6 * W;
pub const BREAK: f32 = 6.6;
const HZ: usize = 72;
type Pose = [V; N];
pub(super) struct Motion {
    samples: Vec<Pose>,
}
fn delta(a: V, b: V) -> V {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}
fn norm((x, y, z): V) -> f32 {
    (x * x + y * y + z * z).sqrt()
}
fn add(a: V, b: V, f: f32) -> V {
    (a.0 + b.0 * f, a.1 + b.1 * f, a.2 + b.2 * f)
}
fn rest(k: usize) -> V {
    let (i, j) = ((k % W) as f32, (k / W) as f32 - 6.);
    let v = j * 20.;
    let u = i * 20.;
    let lip = if j.abs() > 5.5 {
        9. + 14. * rnd(k as i32)
    } else {
        0.
    };
    let ridges = 5. * (i * 1.9 + j * 0.63).sin() + 3. * (i * 0.47 - j * 1.83).cos();
    let height = 6.
        + lip
        + ridges
        + 4. * rnd(k as i32 + 48)
        + 0.17 * v.abs() * ease(4., 0., i)
        + 16. * ease(14., 18., i) * ease(1., -5., j);
    (
        580. - u * 0.984 + v * 0.149 - 18. * ease(3., 0., i) * (v / 120.).powi(2)
            + 4. * (hash(i as i32, j as i32) - 0.5),
        v * 0.984 + u * 0.149 + 5. * (rnd(k as i32 + 55) - 0.5),
        height.max(1.),
    )
}
impl Motion {
    pub(super) fn solve() -> Self {
        let shape: Pose = std::array::from_fn(rest);
        let mut links = Vec::new();
        for i in 0..N {
            for (dx, dy, k) in [
                (1, 0, 0.91),
                (0, 1, 0.91),
                (1, 1, 0.65),
                (2, 0, 0.35),
                (0, 2, 0.35),
            ] {
                if i % W + dx >= W || i / W + dy >= H {
                    continue;
                }
                let j = i + dx + dy * W;
                links.push((i, j, norm(delta(shape[i], shape[j])), k));
                if dx == 1 && dy == 1 {
                    links.push((i + 1, i + W, norm(delta(shape[i + 1], shape[i + W])), k))
                }
            }
        }
        let mut pos = shape;
        let mut prev = pos;
        let mut samples = Vec::with_capacity(HZ * 13 + 2);
        for k in 0..=HZ * 13 + 1 {
            let t = k as f32 / HZ as f32;
            let pulse = |a: f32, b: f32| (-((t - a) / b).powi(2)).exp();
            let gust = 0.79 * pulse(1.43, 0.57)
                + 0.91 * pulse(3.43, 0.52)
                + 1.08 * pulse(6.23, 0.87)
                + 0.71 * pulse(8.43, 0.46)
                + 0.45 * pulse(10.24, 0.39);
            let dt = 1. / HZ as f32;
            for i in 0..N {
                let p = pos[i];
                let vel = delta(p, prev[i]);
                prev[i] = p;
                let u = (i % W) as f32 / 18.;
                let v = (i / W) as f32 / 12.;
                let drag = if p.2 < shape[i].2 + 1. { 0.59 } else { 0.939 };
                let flow = gust
                    * (0.69
                        + 0.59 * u
                        + 0.48 * (1. - v)
                        + 0.42 * ease(5.1, 5.9, t) * (1. - u)
                        + 0.094 * (t * 7. - u * 3. + v * 2.).sin());
                let accel = (
                    -flow * 404.,
                    -flow * 86.,
                    (flow * 1120. / (1. + (p.2 / 104.).powi(2)) - 1000.),
                );
                pos[i] = add(
                    add(p, (vel.0 * drag, vel.1 * drag, vel.2 * 0.948), 1.),
                    accel,
                    dt * dt,
                );
            }
            for pass in 0..7 {
                for l in 0..links.len() {
                    let (i, j, r, strength) = links[if pass % 2 == 0 {
                        l
                    } else {
                        links.len() - 1 - l
                    }];
                    let d = delta(pos[j], pos[i]);
                    let corr = 0.5 * strength * (1. - r / norm(d).max(0.001));
                    pos[i] = add(pos[i], d, corr);
                    pos[j] = add(pos[j], d, -corr)
                }
                for i in 0..N {
                    // Residual creases keep the foil from ironing itself flat on landing.
                    pos[i].2 = pos[i].2.max(shape[i].2);
                    if pos[i].0 > 547. && pos[i].1.abs() < 76. {
                        pos[i].0 = pos[i].0.min(581. + 0.003 * pos[i].1.powi(2))
                    }
                }
                if t < BREAK {
                    let d = delta(pos[PIN], (581., 0., 23.));
                    let radius = 2. + 17. * ease(5.72, BREAK, t);
                    if norm(d) > radius {
                        let fix = delta(add((581., 0., 23.), d, radius / norm(d)), pos[PIN]);
                        // Distribute tension across the sticky patch instead of stretching a single vertex.
                        for row in 2..=10 {
                            for col in 0..5 {
                                let distance = (row as f32 - 6.).powi(2) + (col as f32).powi(2);
                                let q = row * W + col;
                                pos[q] = add(pos[q], fix, 1. / (1. + distance * 0.12));
                                pos[q].2 = pos[q].2.max(shape[q].2);
                            }
                        }
                    }
                }
            }
            samples.push(pos)
        }
        Self { samples }
    }
    pub(super) fn at(&self, t: f32) -> Pose {
        let f = t * HZ as f32;
        let n = f as usize;
        std::array::from_fn(|i| {
            let a = self.samples[n][i];
            let b = self.samples[n + 1][i];
            add(a, delta(b, a), f.fract())
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adhesion_and_carpet_contact() {
        let m = Motion::solve();
        for (k, s) in m.samples.iter().enumerate() {
            if (k as f32) < BREAK * HZ as f32 {
                assert!(norm(delta(s[PIN], (581., 0., 23.))) < 66.01)
            }
            for (i, p) in s.iter().enumerate() {
                assert!(p.0.is_finite() && p.1.is_finite() && p.2 >= rest(i).2 && p.2 < 200.);
                if i % W != 0 {
                    assert!(
                        (norm(delta(*p, s[i - 1])) - norm(delta(rest(i), rest(i - 1)))).abs() < 4.,
                        "frame {k}, point {i} {p:?} {:?}",
                        s[i - 1]
                    )
                }
            }
        }
        assert!(
            m.at(12.99)
                .iter()
                .enumerate()
                .all(|(i, p)| p.2 < rest(i).2 + 2.)
        );
    }
}
