//! One sagittal stride, anchored to the foot carrying the weight.
//! Phase and swing timing reference: CMU Graphics Lab Motion Capture Database,
//! subject 35, walk 01 (mocap.cs.cmu.edu/subjects/35/35_01.amc).
//! Angles are retargeted to the drawing's neutral upright leg and shoe last.
use super::{foot::Shoe, *};
const THIGH: f32 = 42.;
const SHIN: f32 = 41.;
// Thigh from vertical, knee flexion, and shoe pitch in degrees, heel strike first.
const POSES: [[f32; 3]; 20] = [
    [24., 6., -12.],
    [24., 13., -5.],
    [22., 16., 0.],
    [19., 14., 0.],
    [15., 10., 0.],
    [11., 7., 0.],
    [7., 5., 0.],
    [2., 5., 1.],
    [-3., 6., 4.],
    [-8., 8., 9.],
    [-12., 13., 18.],
    [-13., 23., 31.],
    [-10., 36., 45.],
    [-3., 50., 58.],
    [7., 61., 59.],
    [16., 64., 47.],
    [23., 60., 30.],
    [28., 49., 13.],
    [30., 33., 0.],
    [28., 16., -8.],
];

#[derive(Clone, Copy)]
pub(in crate::scene::additional_studies) struct Leg {
    pub knee: Pt,
    pub shoe: Shoe,
}
pub(in crate::scene::additional_studies) struct Walk {
    pub hip: Pt,
    pub legs: [Leg; 2],
}
struct Phase {
    u: f32,
    ankle: Pt,
    pitch: f32,
    planted: Shoe,
}
impl Phase {
    fn new(u: f32, stride: f32) -> Self {
        let pos = u * POSES.len() as f32;
        let j = pos.floor() as usize;
        let at = |offset| POSES[(j + offset) % 20];
        let f = pos.fract();
        let angle = |k: usize| {
            let [a, b, c, d] = [at(19)[k], at(0)[k], at(1)[k], at(2)[k]];
            (b + 0.5
                * f
                * (c - a + f * (2. * a - 5. * b + 4. * c - d + f * (3. * (b - c) + d - a))))
                .to_radians()
        };
        let thigh = angle(0);
        let shin = thigh - angle(1);
        let pitch = 0.61 * angle(2);
        let ankle = (
            THIGH * thigh.sin() + SHIN * shin.sin(),
            -THIGH * thigh.cos() - SHIN * shin.cos(),
        );
        let planted = Shoe::pose(stride * (0.25 - u), 0., pitch);
        Self {
            u,
            ankle,
            pitch,
            planted,
        }
    }
    fn supported_x(&self) -> f32 {
        self.planted.ankle().0 - self.ankle.0
    }
    fn supported_height(&self, hip_x: f32) -> f32 {
        let (x, y) = self.planted.ankle();
        let leg_length_sq = self.ankle.0.powi(2) + self.ankle.1.powi(2);
        y + (leg_length_sq - (x - hip_x).powi(2)).max(0.).sqrt()
    }
    fn leg(&self, hip: Pt, stride: f32) -> Leg {
        let shoe = if self.u <= 0.60 {
            self.planted
        } else {
            // Toe-off and the next heel strike are a stride apart on the
            // pavement. Move between those footprints with zero endpoint
            // velocity in world space, keeping the toe close to the ground.
            let swing = ((self.u - 0.60) / 0.40).clamp(0., 1.);
            let advance = swing * swing * (3. - 2. * swing);
            let arch = (PI * swing).sin().powi(2);
            Shoe::pose(stride * (0.25 - self.u + advance), 3.8 * arch, self.pitch)
        };
        let ankle = shoe.ankle();
        let (dx, dy) = (ankle.0 - hip.0, ankle.1 - hip.1);
        let length = dx.hypot(dy);
        let along = (THIGH * THIGH - SHIN * SHIN + length * length) / (2. * length);
        let perp = (THIGH * THIGH - along * along).max(0.).sqrt();
        let knee = (
            hip.0 + (dx * along - dy * perp) / length,
            hip.1 + (dy * along + dx * perp) / length,
        );
        Leg { knee, shoe }
    }
}
impl Walk {
    pub(super) fn stride(seed: i32) -> f32 {
        106. + 12. * hash(seed, 27)
    }
    pub(in crate::scene::additional_studies) fn at(distance: f32, stride: f32) -> Self {
        let f = (distance / stride).rem_euclid(1.);
        let a = Phase::new(f, stride);
        let b = Phase::new((f + 0.5).fract(), stride);
        let (new, old) = if f < 0.5 { (&a, &b) } else { (&b, &a) };
        let w = ease(0., 0.1, new.u);
        // Most of the body's momentum carries through the exchange of feet.
        // Retarget knee flexion vertically around that moving centre of mass.
        let hip_x = 0.12 * lerp(old.supported_x(), new.supported_x(), w);
        let mut h = lerp(old.supported_height(hip_x), new.supported_height(hip_x), w);
        for p in [&a, &b] {
            if p.u <= 0.6 {
                let (x, y) = p.planted.ankle();
                h = h.min(
                    y + ((THIGH + SHIN - 0.025).powi(2) - (hip_x - x).powi(2))
                        .max(0.)
                        .sqrt(),
                );
            }
        }
        let hip = (hip_x, h);
        Self {
            hip,
            legs: [a.leg(hip, stride), b.leg(hip, stride)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_speed_carries_through_each_step() {
        for stride in [106., 112., 118.] {
            let dx = stride / 360.;
            for i in 0..360 {
                let d = i as f32 * dx;
                let speed = 1. + (Walk::at(d + dx, stride).hip.0 - Walk::at(d, stride).hip.0) / dx;
                assert!((0.85..1.15).contains(&speed), "phase {i} speed {speed}");
            }
        }
    }
    #[test]
    fn weight_bearing_leg_extends_and_swing_foot_clears_ground() {
        for stride in [106., 112., 118.] {
            for frame in 0..240 {
                let u = frame as f32 / 240.;
                let w = Walk::at(u * stride, stride);
                let p = w.legs[0];
                let ankle = p.shoe.ankle();
                let span = (ankle.0 - w.hip.0).hypot(ankle.1 - w.hip.1);
                let flex = ((span * span - THIGH * THIGH - SHIN * SHIN) / (2. * THIGH * SHIN))
                    .clamp(-1., 1.)
                    .acos()
                    .to_degrees();
                if (0.23..0.42).contains(&u) {
                    assert!(flex < 11., "midstance {u} {flex}");
                }
                if (0.69..0.77).contains(&u) {
                    let clearance = p
                        .shoe
                        .contacts()
                        .iter()
                        .map(|((_, h), _)| *h)
                        .fold(f32::MAX, f32::min);
                    assert!(
                        flex > 12. && (1.0..5.0).contains(&clearance),
                        "at {u} stride {stride} flex {flex} clearance {clearance}"
                    );
                }
                if u < 0.60 {
                    assert!(p.shoe.contacts().iter().any(|((_, h), _)| *h < 0.65));
                }
            }
        }
    }
}
