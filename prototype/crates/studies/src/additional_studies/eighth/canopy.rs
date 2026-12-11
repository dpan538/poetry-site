//! One street tree, in the same coordinates as the doorway. Sections of
//! the crown nearer the sun cast a different shadow from sections near the shop.
use super::*;

#[derive(Clone, Copy)]
struct Joint {
    x: f32,
    y: f32,
    z: f32,
    flex: f32,
}
impl Joint {
    fn offset(self, x: f32, y: f32, z: f32, flex: f32) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            z: self.z + z,
            flex,
        }
    }
    fn projected(self, sun: Pt, t: f32) -> Pt {
        let wave = t * 0.84 - self.x * 0.006 + self.z * 0.76;
        let gust = (noise(wave, self.y * 0.003) - 0.46) * 2.8;
        let flutter = (wave * 2.7 + self.y * 0.011).sin() * gust;
        let z = self.z + self.flex * (0.012 * gust + 0.008 * flutter);
        (
            self.x + z * sun.0 + self.flex * gust * 2.4,
            self.y + z * sun.1 + self.flex * (0.57 * gust + 0.54 * flutter),
        )
    }
}
struct Limb {
    a: Joint,
    b: Joint,
    radius: f32,
}
struct Leaf {
    joint: Joint,
    length: f32,
    width: f32,
    angle: f32,
    depth_tilt: f32,
    phase: f32,
}
pub(super) struct Tree {
    limbs: Vec<Limb>,
    leaves: Vec<Leaf>,
    light: Art,
}
impl Tree {
    pub(super) fn new() -> Self {
        let mut tree = Self {
            limbs: Vec::new(),
            leaves: Vec::new(),
            light: Art::new(360, 225),
        };
        // The raster includes a margin around the shop: floor and side-wall
        // rays can meet the doorway plane outside the bounds of the picture.
        tree.light.unit = 4.;
        let base = Joint {
            x: -132.,
            y: 515.,
            z: -2.72,
            flex: 0.,
        };
        let fork = base.offset(42., -276., 0.16, 0.);
        let elbow = fork.offset(116., -154., -0.48, 0.2);
        tree.limbs.push(Limb {
            a: base,
            b: fork,
            radius: 22.,
        });
        tree.limbs.push(Limb {
            a: fork,
            b: elbow,
            radius: 16.,
        });
        // One high limb reaches over the sidewalk; a separate lower crown
        // grows over the road. Their sun paths cross at different times.
        let ridge = elbow.offset(153., -79., 1.16, 0.55);
        tree.limbs.push(Limb {
            a: elbow,
            b: ridge,
            radius: 9.,
        });
        tree.shoot(ridge, 0.21, 231., 7., 0.66, 3, 94);
        tree.shoot(elbow, -0.36, 293., 11., -0.82, 3, 8);
        tree.shoot(elbow, -1.34, 175., 9., -0.55, 3, 29);
        tree.shoot(fork, -1.87, 200., 10., -0.94, 3, 41);
        tree.shoot(fork, 0.41, 226., 6.9, -0.67, 3, 69);
        tree.shoot(fork, 0.07, 188., 7.4, 0.79, 3, 52);
        tree
    }

    fn shoot(
        &mut self,
        start: Joint,
        angle: f32,
        length: f32,
        radius: f32,
        dz: f32,
        order: i32,
        id: i32,
    ) {
        let mut node = start;
        let curve = (hash(id, 9) - 0.5) * 0.58;
        for i in 0..4 {
            let progress = (i + 1) as f32 / 4.;
            let turn = angle + curve * progress + 0.18 * (hash(id, i) - 0.5);
            let next = node.offset(
                length * 0.25 * turn.cos(),
                length * 0.25 * turn.sin(),
                (node.z + dz * 0.25).clamp(-4.8, -0.32) - node.z,
                start.flex + progress * (if order > 1 { 0.55 } else { 2.1 }),
            );
            self.limbs.push(Limb {
                a: node,
                b: next,
                radius: radius * (1. - 0.38 * progress),
            });
            if order <= 1 && i > 0 {
                let count = ((length * 0.25 / 7.0).round() as i32).clamp(2, 6);
                for j in 0..count {
                    let seed = id * 71 + i * 9 + j;
                    let k = (j as f32 + 0.18 + 0.64 * hash(seed, 7)) / count as f32;
                    let side = if (j + i + id) % 2 == 0 { 1. } else { -1. };
                    self.leaves.push(Leaf {
                        joint: node.offset(
                            (next.x - node.x) * k,
                            (next.y - node.y) * k,
                            (next.z - node.z) * k,
                            lerp(node.flex, next.flex, k),
                        ),
                        length: 8. + 7.5 * hash(seed, 6),
                        width: 3.8 + 3.6 * hash(seed, 5),
                        angle: turn + side * (0.54 + 0.92 * rnd(seed)),
                        depth_tilt: 1.65 * (hash(seed, 1) - 0.5),
                        phase: TAU * hash(seed, 4),
                    });
                }
            }
            node = next;
            if order > 0 && (i == 1 || i == 3 || (i == 2 && hash(id, 21) > 0.6)) {
                let seed = id * 5 + i + 1;
                let sign = if (id + i) % 2 == 0 { 1. } else { -1. };
                let split = if i == 3 { 0.39 } else { 0.87 };
                self.shoot(
                    node,
                    turn + sign * split * (0.55 + hash(seed, 4)),
                    length * (0.47 + 0.29 * hash(seed, 2)),
                    radius * 0.54,
                    (1.6 * hash(seed, 3) - 0.8) + 0.22 * dz,
                    order - 1,
                    seed,
                );
            }
        }
    }

    pub(super) fn cast(&mut self, sun: Pt, t: f32) {
        self.light.px.fill([1.; 3]);
        let on_map = |(x, y): Pt| (x + 210., y + 150.);
        for limb in &self.limbs {
            let (x, y) = on_map(limb.a.projected(sun, t));
            let (bx, by) = on_map(limb.b.projected(sun, t));
            let (dx, dy) = (bx - x, by - y);
            let inv = 1. / (dx * dx + dy * dy).max(0.1);
            let depth = (limb.a.z + limb.b.z) * 0.5;
            let layer = Self::layer(depth);
            let penumbra = 1.7 + depth.abs() * 1.6;
            let opacity = (limb.radius / (penumbra + 0.75)).min(1.);
            let r = limb.radius + penumbra;
            self.light.area(
                x.min(bx) - r,
                y.min(by) - r,
                x.max(bx) + r,
                y.max(by) + r,
                |u, v, b| {
                    let k = ((u - x) * dx + (v - y) * dy) * inv;
                    let k = k.clamp(0., 1.);
                    let d = (u - x - dx * k).hypot(v - y - dy * k);
                    let a = ease(limb.radius - penumbra, r, d);
                    let mut beam = b;
                    beam[layer] = beam[layer].min(1. - 0.90 * opacity * (1. - a));
                    beam
                },
            );
        }
        for leaf in &self.leaves {
            let (stem_x, stem_y) = on_map(leaf.joint.projected(sun, t));
            let wind = t * 0.84 - leaf.joint.x * 0.006 + leaf.joint.z * 0.76;
            let gust = (noise(wind, leaf.joint.y * 0.003) - 0.46) * 2.8;
            let layer = Self::layer(leaf.joint.z);
            let angle = leaf.angle + 0.13 * gust;
            let (sa, ca) = angle.sin_cos();
            let (sp, cp) = (leaf.depth_tilt + 0.27 * gust).sin_cos();
            let (sr, cr) =
                (leaf.phase + 0.48 * gust + 0.14 * (t * 3. + leaf.phase).sin()).sin_cos();
            // Project both axes of the moving leaf plane. A blade can turn
            // edge-on, lengthen, or overlap a different twig as the sun passes.
            let ax = leaf.length * (ca * cp + sp * sun.0 / 233.33);
            let ay = leaf.length * (sa * cp + sp * sun.1 / 233.33);
            let bx = leaf.width * (-sa * cr - ca * sp * sr + cp * sr * sun.0 / 233.33);
            let by = leaf.width * (ca * cr - sa * sp * sr + cp * sr * sun.1 / 233.33);
            let (x, y) = (stem_x + ax, stem_y + ay);
            let pen = 1.5 + 1.2 * leaf.joint.z.abs();
            let xx = ax * ax + bx * bx + pen * pen;
            let yy = ay * ay + by * by + pen * pen;
            let xy = ax * ay + bx * by;
            let inv = 1. / (xx * yy - xy * xy).max(1.);
            // Conserve intercepted light as the penumbra broadens. Thin,
            // edge-on leaves lose contrast rather than leaving solid streaks.
            let opacity = ((ax * by - ay * bx).abs() * inv.sqrt()).min(1.);
            let rx = 1.54 * xx.sqrt();
            let ry = 1.54 * yy.sqrt();
            self.light.area(x - rx, y - ry, x + rx, y + ry, |u, v, b| {
                let (du, dv) = (u - x, v - y);
                let radius2 = (yy * du * du - 2. * xy * du * dv + xx * dv * dv) * inv;
                let cover = ease(2.35, 0.08, radius2);
                let mut beam = b;
                beam[layer] *= 1. - 0.84 * opacity * cover;
                beam
            });
        }
    }
    fn layer(z: f32) -> usize {
        if z < -2.55 {
            0
        } else if z < -1.24 {
            1
        } else {
            2
        }
    }
    pub(super) fn transmission(&self, u: f32, v: f32, receiver_z: f32) -> f32 {
        let (x, y) = (u + 210., v + 150.);
        if x < 0.
            || y < 0.
            || x >= self.light.unit * self.light.w as f32
            || y >= self.light.unit * self.light.h as f32
        {
            return 1.;
        }
        let [far, middle, near] = self.light.at(x, y);
        far * middle * lerp(1., near, ease(-1.24, -0.32, receiver_z))
    }
}
