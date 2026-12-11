use super::*;
fn line_y(x: f32) -> f32 {
    let u = x - 252.;
    274. + u * 0.22 + 18. * (u * 0.017).sin() + 7. * (u * 0.037).sin()
}
pub(super) fn paper(p: &mut Art) -> Ink {
    p.all(|x, y, _| {
        let u = x + y * 0.053;
        let tone = 0.55
            + 0.13 * noise(x * 0.007, y * 0.007)
            + 0.15 * noise(x * 0.16, y * 0.39)
            + 0.16 * hash(x as i32, y as i32);
        let spine = ease(90., 0., (u - 909.).abs());
        let a = grad(0xb59272, 0xfff4d5, tone);
        mul(
            a,
            1. - 0.45 * spine
                - 0.29 * ease(14., 0., (u - 910.).abs())
                - 0.17 * ease(860., 1050., u),
        )
    });
    for i in -1..13 {
        let y = 42. + i as f32 * 49.;
        p.stroke((0., y), (904., y + 26.), 1.3, 0x446176, 0.31);
        p.stroke((918., y + 26.), (1020., y + 17.), 1., 0x446176, 0.23)
    }
    p.stroke((123., 0.), (94., 600.), 2., 0xbb5340, 0.4);
    for i in 0..6 {
        let y = [42., 91., 140., 189., 483., 532.][i];
        let mut x = 148. + rnd(i as i32) * 35.;
        for j in 1..68 {
            if x > 768. - rnd(i as i32) * 135. {
                break;
            }
            let seed = i as i32 * 125 + j;
            let v = y + x * 0.029 - 6. + 2.3 * (x * 0.07).sin() + 2. * rnd(seed);
            let h = 6. + rnd(seed) * 9. + if hash(seed, 2) > 0.78 { 15. } else { 0. };
            let w = 5. + hash(seed, 1) * 11.;
            if hash(seed, 5) > 0.71 {
                p.egg(
                    x + w * 0.5,
                    v - h * 0.47,
                    w * 0.42,
                    h * 0.56,
                    0.58,
                    0x514041,
                    0.2,
                );
                p.stroke((x, v), (x + w * 1.7, v - 2.), 1.8, 0x4d3435, 0.43);
                if hash(seed, 1) > 0.53 {
                    p.stroke(
                        (x + w, v - h),
                        (x + w * 0.14, v + h * 0.49),
                        1.6,
                        0x4b3232,
                        0.59,
                    )
                }
                x += w * 1.74;
                continue;
            }
            p.egg(
                x + w * 0.5,
                v - h * 0.37,
                w * 0.45,
                h * 0.55,
                0.55,
                0x52403d,
                0.13,
            );
            p.stroke((x, v), (x + w * 0.74, v - h), 1.9, 0x53463e, 0.36);
            p.stroke(
                (x + w * 0.74, v - h),
                (x + w * 0.58, v + 3.),
                1.3,
                0x3e3341,
                0.42,
            );
            p.stroke(
                (x + w * 0.58, v + 3.),
                (x + w + 2., v - 4.),
                1.6,
                0x2a2330,
                0.41,
            );
            x += w + if hash(seed, 5) > 0.84 { 16. } else { 0. }
        }
    }
    for i in 0..28 {
        let x = 380. + i as f32 * 8.;
        let y = 258. + x * 0.022;
        p.stroke((x, y), (x + 8., y - 17. * rnd(i)), 2., 0x4c3b38, 0.31);
        p.stroke((x + 1., y - 7.), (x + 10., y), 1., 0x4c3b38, 0.25)
    }
    p.glow(496., 259., 140., 25., 0xffebc8, 0.68);
    grain(p, 0.074);
    // Folds, page curl and a sliver of the cloth bookmark at the binding.
    p.all(|x, y, b| {
        let v = x + 0.053 * y;
        let s = 0.85 + 0.13 * ease(0., 520., x) + 0.085 * noise(x * 0.003, y * 0.006);
        let edge = 0.08 * ease(78., 0., (v - 833.).abs()) - 0.18 * ease(55., 0., (v - 902.).abs());
        mul(b, s + edge)
    });
    p.poly(
        &[
            (904., 0.),
            (938., 0.),
            (917., 223.),
            (905., 204.),
            (885., 217.),
        ],
        0x742132,
    );
    p.line((909., 0.), (891., 209.), 2., 0xb56a4c);
    p.line((932., 0.), (914., 211.), 1.8, 0xbd6853);
    Ink::spread(p)
}
fn nib(p: &mut Art, d: f32) {
    let a = |u: f32, v: f32| {
        (
            252. + d * 0.36 - u * 0.616 + v * 0.788,
            274. - d - u * 0.788 - v * 0.616,
        )
    };
    let metal = [
        a(0., 0.),
        a(73., -27.),
        a(137., -56.),
        a(228., -39.),
        a(228., 39.),
        a(137., 56.),
        a(73., 27.),
    ];
    p.veil(&metal, 0x996028, 1.);
    p.area(63., 66. - d, 257. + d * 0.36, 276. - d, |x, y, b| {
        let (r, s) = (x - 252. - d * 0.36, y - 274. + d);
        let u = -0.616 * r - 0.788 * s;
        let v = (0.788 * r - 0.616 * s)
            / (if u < 73. {
                u * 0.37
            } else if u < 137. {
                27. + (u - 73.) * 0.45
            } else {
                56. - (u - 137.) * 0.187
            })
            .max(1.);
        if !(0. ..=226.).contains(&u) || v.abs() > 1. {
            return b;
        }
        let l = 0.35
            + 0.26 * (v * 5. + 0.3).sin()
            + 0.57 * ease(0.24, 0., (v + 0.61).abs())
            + 0.4 * ease(0.19, 0., (v - 0.32).abs())
            + 0.13 * noise(u * 0.033, v * 30.);
        grad(0x573013, 0xffefad, l)
    });
    for side in [-1., 1.] {
        p.curve(
            a(24., side * 6.),
            a(80., side * 11.),
            a(140., side * 46.),
            2.,
            0xffe6a3,
        );
        p.curve(
            a(74., side * 13.),
            a(172., side * 50.),
            a(192., side * 8.),
            2.,
            0x77431b,
        );
        p.curve(
            a(111., side * 12.),
            a(132., side * 36.),
            a(161., side * 8.),
            2.,
            0xffdf8d,
        )
    }
    p.line(a(0., 0.), a(86., 0.), 2.6, 0x161b23);
    for (u, r, h) in [
        (86., 7., 0x271c1b),
        (141., 11., 0x664327),
        (141., 8., 0xecba66),
        (141., 5., 0x664327),
    ] {
        let (x, y) = a(u, 0.);
        p.oval(x, y, r, r, h)
    }
    for (u, v, col) in [
        (192., 64., 0x161616),
        (201., 63., 0xbd853d),
        (209., 67., 0x15222e),
        (235., 69., 0x040f19),
    ] {
        p.poly(&[a(u, -v), a(u, v), a(511., v), a(511., -v)], col)
    }
    p.stroke(a(220., 31.), a(490., 31.), 16., 0x80a1a1, 0.37);
    p.stroke(a(220., 35.), a(490., 35.), 3., 0xcfe7df, 0.65)
}

use std::{cmp::Reverse, collections::BinaryHeap};
pub(super) struct Ink {
    // Time of first arrival, and depth of the wet film, in paper coordinates.
    cells: Vec<(usize, f32, f32)>,
}
impl Ink {
    fn spread(p: &Art) -> Self {
        let mut wet = Art::new(p.w, p.h);
        // Absorbency is invisible until the nib touches the paper.
        // These are permeabilities, not ink marks. Only the nib feeds the stain.
        for j in 0..=158 {
            let x = 252. + j as f32 * 3.1;
            let y = line_y(x);
            let r = 16. + 4. * (x * 0.046).cos() + 16. * ease(290., 675., x);
            wet.glow(x, y, r * 1.35, r * 1.6, 0xffffff, 0.64);
        }
        wet.glow(252., 274., 54., 54., 0xffffff, 1.);
        // Softly feathered damp patches follow the fibres along the bank.
        // Overlapping washes avoid a row of sharp, evenly spaced tributaries.
        for j in 0..85 {
            let x = 278. + rnd(j) * 363.;
            let side = if j % 2 == 0 { -1. } else { 1. };
            let y = line_y(x) + side * (11. + hash(87, j) * 18.);
            if side < 0. && y < 285. && x > 369. && x < 606. {
                continue;
            }
            wet.glow(
                x,
                y,
                9. + hash(j, 41) * 24.,
                6. + hash(j, 68) * 15.,
                0xffffff,
                0.29 + hash(55, j) * 0.4,
            )
        }
        let mut cost = vec![0.; p.px.len()];
        let mut film = vec![0.; cost.len()];
        for j in 0..p.h {
            for i in 0..p.w {
                let id = i + j * p.w;
                let x = (i as f32 + 0.5) * p.unit;
                let y = (j as f32 + 0.5) * p.unit;
                if x < 175. || x > 871. || y < 145. || y > 523. {
                    continue;
                }
                let n = noise(x * 0.034, y * 0.047) * 0.55
                    + noise(x * 0.11, y * 0.19) * 0.30
                    + hash(i as i32, j as i32) * 0.15;
                let bowl =
                    1. - ((x - 724.) * 0.89).hypot((y - 374.) * 1.08) / 105. + (n - 0.5) * 0.24;
                let pulp = wet.px[id][0].max(ease(-0.03, 0.22, bowl));
                let d = (pulp + 0.74 * (n - 0.52)).clamp(0., 1.);
                film[id] = d;
                cost[id] = p.unit
                    * (0.0114 + 0.055 * (1. - d).powi(3) + 0.29 * ease(0.32, 0.08, d))
                    * (1.56 - 0.98 * n);
            }
        }
        let source = (274. / p.unit) as usize * p.w + (252. / p.unit) as usize;
        let mut times = vec![u32::MAX; cost.len()];
        times[source] = 0;
        let mut queue = BinaryHeap::from([Reverse((0u32, source))]);
        let w = p.w as isize;
        while let Some(Reverse((t, i))) = queue.pop() {
            if t != times[i] || t >= 11900 {
                continue;
            }
            for off in [-w - 1, -w, -w + 1, -1, 1, w - 1, w, w + 1] {
                let k = (i as isize + off) as usize;
                if cost[k] == 0. {
                    continue;
                }
                let distance = if off.abs() == 1 || off.abs() == w {
                    1.
                } else {
                    1.414
                };
                let speed = if off == 1 {
                    0.92
                } else if off < 0 {
                    1.12
                } else {
                    1.
                };
                let time = t + ((cost[i] + cost[k]) * 500. * distance * speed) as u32;
                if time < times[k] {
                    times[k] = time;
                    queue.push(Reverse((time, k)))
                }
            }
        }
        let cells = times
            .iter()
            .enumerate()
            .filter(|(_, ms)| **ms < 11800)
            .map(|(i, ms)| (i, 1.24 + *ms as f32 * 0.001, film[i]))
            .collect();
        Self { cells }
    }
    pub(super) fn flow(&self, p: &mut Art, t: f32) {
        let h = 42. * ease(1.24, 0., t) + 63. * ease(6., 8.9, t);
        for &(i, arrival, film) in &self.cells {
            let age = t - arrival;
            if age < 0. {
                continue;
            }
            let x = (i % p.w) as f32 * p.unit;
            let y = (i / p.w) as f32 * p.unit;
            let grain = hash(x as i32, y as i32);
            // Pigment is deposited first near the nib. The solvent travels farther
            // into the fibres than the dye, leaving the edge pale and uneven.
            let distance = (x - 252.).hypot(y - 274.);
            let dilution = 1. - (-distance / 412.).exp();
            let rim = ease(0.85, 0.12, film);
            let coverage = ease(0., 0.78, age) * ease(-0.12, 0.8, film + 0.12 * grain);
            let dry = ease(0.1, 5.6, age);
            let saturation = coverage * (1. - 0.61 * dilution - 0.13 * rim - 0.09 * dry).max(0.08);
            let pock = ((x - 724.) * 0.89).hypot((y - 374.) * 1.08);
            let lake = ease(101., 68., pock);
            let damp = (0.62 * ease(4.6, 0.2, age) + 0.38 * lake) * film;
            let tint = grad(
                0x132d4f,
                0x5987a4,
                0.55 * (1. - film) + grain * 0.29 + ease(1., 0., age) * 0.22,
            );
            let pigment = mix(c(0x071329), c(0x24528b), dilution + 0.27 * rim);
            let mut color = mix(pigment, tint, damp * 0.29);
            let wet_edge = 0.14 * (1. - ease(0., 6., age)) * film * rim;
            color = mix(color, c(0xadccde), wet_edge);
            let paper = p.px[i];
            let stained = std::array::from_fn(|k| paper[k] * (color[k] + 0.09 * rim).min(1.));
            p.px[i] = mix(paper, stained, saturation);
        }
        // Cast shadow moves away from the contact point as the nib is withdrawn.
        for k in 0..9 {
            let u = k as f32 / 8.;
            let x = 252. + h * 0.36;
            let y = 274. - h;
            p.veil(
                &[
                    (x + 6. + 0.35 * h, y + 9. + 0.8 * h),
                    (x - 122. - u * 14., y - 43. + u * 17.),
                    (x - 240., y - 175. + u * 20.),
                    (x - 71., y - 115.),
                ],
                0x472d21,
                0.032,
            )
        }
        nib(p, h);
        let x = 252. + h * 0.36;
        let y = 274. - h;
        let r = 1.4 + 4.7 * ease(0., 1.24, t) * ease(2., 1.25, t);
        p.oval(x, y, r, r, 0x09172a);
        p.glow(x - 1., y - 2., r * 0.71, r * 0.58, 0xccf1ff, 0.9)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ink_must_flow_from_the_tip() {
        let mut p = Art::new(646, 380);
        let stain = paper(&mut p);
        let blank = p.clone();
        stain.flow(&mut p, 1.23);
        for y in 0..p.h {
            for x in p.w / 3..p.w {
                let k = y * p.w + x;
                assert_eq!(p.px[k], blank.px[k]);
            }
        }
        let start = stain.cells.iter().filter(|(_, a, _)| *a <= 1.24).count();
        assert_eq!(start, 1);
        let center = stain
            .cells
            .iter()
            .find(|(i, _, _)| *i == (374. / p.unit) as usize * p.w + (724. / p.unit) as usize)
            .unwrap();
        assert!(center.1 > 5. && center.1 < 9.5, "pool time {}", center.1);
    }
}
