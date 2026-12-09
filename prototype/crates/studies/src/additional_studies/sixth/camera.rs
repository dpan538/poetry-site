use super::super::paint::{Painting, Point};

pub(super) type Vec3 = [f32; 3];

pub(super) fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(v: Vec3) -> Vec3 {
    let length = dot(v, v).sqrt();
    v.map(|value| value / length)
}

#[derive(Clone, Copy)]
pub(super) struct Camera {
    pub(super) eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    focal: f32,
}

impl Camera {
    pub(super) fn new(eye: Vec3, target: Vec3, focal: f32) -> Self {
        let forward = unit(std::array::from_fn(|i| target[i] - eye[i]));
        let right = unit([forward[2], 0., -forward[0]]);
        let up = [
            forward[1] * right[2],
            forward[2] * right[0] - forward[0] * right[2],
            -forward[1] * right[0],
        ];
        Self {
            eye,
            right,
            up,
            forward,
            focal,
        }
    }

    pub(super) fn point(self, world: Vec3) -> Point {
        let delta = std::array::from_fn(|i| world[i] - self.eye[i]);
        let depth = dot(delta, self.forward).max(0.06);
        [
            0.5 + dot(delta, self.right) * self.focal / (depth * 1.7),
            0.5 - dot(delta, self.up) * self.focal / depth,
        ]
    }

    fn depth(self, world: Vec3) -> f32 {
        dot(
            std::array::from_fn(|i| world[i] - self.eye[i]),
            self.forward,
        )
    }

    pub(super) fn scale(self, world: Vec3) -> f32 {
        self.focal / self.depth(world).max(0.06)
    }

    pub(super) fn ray(self, [x, y]: Point) -> Vec3 {
        let u = (x - 0.5) * 1.7 / self.focal;
        let v = (0.5 - y) / self.focal;
        std::array::from_fn(|i| self.forward[i] + u * self.right[i] + v * self.up[i])
    }

    pub(super) fn plane(self, uv: Point, axis: usize, level: f32) -> Option<(Vec3, f32)> {
        let ray = self.ray(uv);
        let distance = (level - self.eye[axis]) / ray[axis];
        (distance.is_finite() && distance > 0.06)
            .then(|| std::array::from_fn(|i| self.eye[i] + ray[i] * distance))
            .map(|hit| (hit, distance))
    }

    pub(super) fn polygon<const N: usize>(self, p: &mut Painting, points: [Vec3; N], ink: u32) {
        self.translucent(p, points, ink, 1.);
    }

    pub(super) fn translucent<const N: usize>(
        self,
        p: &mut Painting,
        points: [Vec3; N],
        ink: u32,
        opacity: f32,
    ) {
        const NEAR: f32 = 0.075;
        let depth = points.map(|point| self.depth(point));
        if depth.iter().all(|d| *d >= NEAR) {
            p.translucent(&points.map(|point| self.point(point)), ink, opacity);
        } else if depth.iter().any(|d| *d >= NEAR) {
            let mut projected = Vec::with_capacity(N + 1);
            let mut previous = N - 1;
            for i in 0..N {
                if (depth[previous] >= NEAR) != (depth[i] >= NEAR) {
                    let u = (NEAR - depth[previous]) / (depth[i] - depth[previous]);
                    projected.push(self.point(mix3(points[previous], points[i], u)));
                }
                if depth[i] >= NEAR {
                    projected.push(self.point(points[i]));
                }
                previous = i;
            }
            if projected.len() >= 3 {
                p.translucent(&projected, ink, opacity);
            }
        }
    }

    pub(super) fn line(self, p: &mut Painting, mut a: Vec3, mut b: Vec3, radius: f32, ink: u32) {
        const NEAR: f32 = 0.075;
        let d0 = self.depth(a);
        let d1 = self.depth(b);
        if d0 < NEAR && d1 < NEAR {
            return;
        }
        if d0 < NEAR {
            a = mix3(a, b, (NEAR - d0) / (d1 - d0));
        }
        if d1 < NEAR {
            b = mix3(b, a, (NEAR - d1) / (d0 - d1));
        }
        let middle = mix3(a, b, 0.5);
        p.line(
            self.point(a),
            self.point(b),
            radius * self.scale(middle),
            ink,
        );
    }

    pub(super) fn plate(self, p: &mut Painting, x: f32, y: f32, z: f32, w: f32, h: f32, ink: u32) {
        self.polygon(
            p,
            [[x, y, z], [x + w, y, z], [x + w, y + h, z], [x, y + h, z]],
            ink,
        );
    }

    pub(super) fn floor(
        self,
        p: &mut Painting,
        [left, near, right, far]: [f32; 4],
        y: f32,
        ink: u32,
    ) {
        self.polygon(
            p,
            [
                [left, y, near],
                [right, y, near],
                [right, y, far],
                [left, y, far],
            ],
            ink,
        );
    }
}
