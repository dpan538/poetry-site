//! A walking shoe rolls from its heel to the ball. The toe box can stay
//! planted as the heel rises. Dimensions are in centimetres in foot space.
use super::*;

#[derive(Clone, Copy)]
pub(in crate::scene::additional_studies) struct Shoe {
    step: f32,
    clearance: f32,
    pitch: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heel_to_ball_roll_keeps_a_contact_through_stance() {
        for i in 0..=50 {
            let phase = i as f32 / 100.;
            let step = 101. * (0.25 - phase);
            let sole = Shoe::pose(step, 0., lerp(-0.20, 0.55, ease(0., 0.5, phase)));
            let points = sole.contacts();
            assert!(points.iter().all(|((_, h), _)| *h >= -0.02));
            assert!(points.iter().any(|((_, h), _)| *h < 0.6));
            if phase > 0.33 {
                let (forefoot, _) = sole.point(11., 0.);
                assert!((forefoot + phase * 101. - 36.25).abs() < 0.001);
            }
        }
        let toe_off = Shoe::pose(0., 0., 0.55);
        assert!(toe_off.point(-4.7, 0.1).1 > 6.);
        assert!(toe_off.point(16.0, 0.24).1 < 0.3);
    }
}
impl Shoe {
    pub(super) fn pose(step: f32, clearance: f32, pitch: f32) -> Self {
        Self {
            step,
            clearance,
            pitch,
        }
    }
    pub(super) fn seated(self, ahead: f32, seated: f32) -> Self {
        Self::pose(
            lerp(self.step, ahead, seated),
            self.clearance * (1. - seated),
            self.pitch * (1. - seated),
        )
    }
    pub(in crate::scene::additional_studies) fn point(&self, along: f32, height: f32) -> Pt {
        let pivot = if self.pitch < 0. { -5.8 } else { 11. };
        let angle = if self.pitch > 0. && along > pivot {
            0.
        } else {
            self.pitch
        };
        let (sn, cs) = angle.sin_cos();
        (
            self.step + pivot + (along - pivot) * cs + height * sn,
            self.clearance - (along - pivot) * sn + height * cs,
        )
    }

    pub(in crate::scene::additional_studies) fn ankle(&self) -> Pt {
        self.point(0., 7.5)
    }
    pub(super) fn contacts(&self) -> [(Pt, f32); 3] {
        [
            (self.point(-4.7, 0.1), 4.2),
            (self.point(10.8, 0.12), 5.8),
            (self.point(16.0, 0.24), 3.9),
        ]
    }

    pub(super) fn paint(&self, mask: &mut Art, project: impl Fn(f32, f32, f32) -> Pt, near: bool) {
        // Cross-sections from the heel cup, past the instep and ball to the
        // round toe. The slight rise under the arch is visible from the side.
        let lasts = [
            (-6.1, 2.7, 6.1, 0.32),
            (-4.8, 3.6, 7.6, 0.10),
            (0., 4.1, 7.8, 0.25),
            (5., 4.1, 6.4, 0.75),
            (10.8, 4.8, 4.5, 0.12),
            (15.8, 4.45, 3.55, 0.20),
            (18.4, 2.85, 2.75, 0.52),
            (19.1, 0.9, 1.85, 0.83),
        ];
        let section = |(f, w, h, sole): (f32, f32, f32, f32)| {
            let p = |side, v| {
                let (forward, height) = self.point(f, v);
                project(side, forward, height)
            };
            [
                p(-w * 0.89, sole),
                p(-w, sole + 1.25),
                p(-w * 0.78, h * 0.82),
                p(0., h),
                p(w * 0.78, h * 0.82),
                p(w, sole + 1.25),
                p(w * 0.89, sole),
            ]
        };
        // Sort the small facets by projected ground position. Both the side
        // view at the kerb and a shoe facing into the shop use the same last.
        let rings = lasts.map(section);
        let heel_nearer = project(0., self.step - 6., 0.).1 > project(0., self.step + 19., 0.).1;
        let left_nearer = project(-4., self.step, 0.).1 > project(4., self.step, 0.).1;
        let shade = |tone: u32| 0xff0000 | ((if near { tone } else { tone * 84 / 100 }) << 8);
        let cap = shade(110);
        mask.poly(&rings[if heel_nearer { 7 } else { 0 }], cap);
        for slot in 0..7 {
            let i = if heel_nearer { 6 - slot } else { slot };
            for side in 0..6 {
                let edge = if left_nearer { 5 - side } else { side };
                let tone = [92, 127, 150, 151, 125, 92][edge];
                mask.poly(
                    &[
                        rings[i][edge],
                        rings[i + 1][edge],
                        rings[i + 1][edge + 1],
                        rings[i][edge + 1],
                    ],
                    shade(tone),
                );
            }
        }
        mask.poly(&rings[if heel_nearer { 0 } else { 7 }], cap);
    }
}
