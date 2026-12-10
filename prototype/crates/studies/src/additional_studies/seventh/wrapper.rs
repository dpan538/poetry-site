use super::ink::*;
pub(super) fn carpet(p: &mut Art) {
    p.all(|x, y, _| {
        let grain = hash(x as i32, y as i32);
        let u = x + 0.46 * y;
        let beam = ease(178., 375., u) * ease(1068., 974., u);
        let warp = x + 0.31 * y + 2. * noise(x * 0.05, y * 0.08);
        let weft = y - 0.2 * x + 1.9 * grain;
        let xx = (warp.rem_euclid(208.) - 104.).abs();
        let yy = (weft.rem_euclid(161.) - 80.5).abs();
        let d = xx + yy * 1.29;
        let f = if d > 97. { 208. - d } else { d };
        let mut rug = grad(0x592032, 0xa13d3e, 0.34 + 0.43 * noise(x / 54., y / 27.));
        if (d - 89.).abs() < 4.
            || (d - 66.).abs() < 2.
            || f < 14.
            || (xx - 26.).abs() + (yy - 20.).abs() < 9.
        {
            rug = mix(rug, c(0xc5855b), 0.54);
        }
        if (d - 79.).abs() < 5. || (xx - 42.).abs() + yy < 11. || (yy - 32.).abs() + xx < 9. {
            rug = mix(rug, c(0x31414c), 0.46);
        }
        let b = mix(mul(rug, 0.44), mix(rug, c(0xffcb89), 0.37), beam);
        mul(
            mix(b, c(0x241933), 0.47 * (1. - beam)),
            0.84 + 0.23 * grain + 0.05 * (weft * 2.7).sin(),
        )
    });
    for i in 0..8700 {
        let x = rnd(i + 872) * 1020.;
        let y = rnd(i - 777) * 600.;
        let a = (x * 0.018).sin() + rnd(i + 9887);
        p.stroke(
            (x, y),
            (x + a * 4., y - 2. - 4. * rnd(i)),
            1.5,
            if i % 3 == 0 { 0x482743 } else { 0xffedd2 },
            0.16,
        )
    }
    for i in 0..6 {
        let x = 74. + i as f32 * 174.;
        p.veil(
            &[(x, 0.), (x + 34., 0.), (x - 350., 600.), (x - 398., 600.)],
            0x463052,
            0.22,
        )
    }
    // The thin shadow touches the lower rim. Carpet fibres remain visible through it.
    p.area(539., 281., 801., 470., |x, y, b| {
        let footprint = |dx: f32, dy: f32| {
            let u = 0.97 * dx - 0.24 * dy;
            let v = 0.24 * dx + 0.97 * dy;
            (u / 108.).hypot(v / 68.)
        };
        let contact = ease(1.055, 0.964, footprint(x - 661., y - 370.));
        let penumbra = ease(1.22, 0.84, footprint(x - 675., y - 378.));
        mul(b, (1. - 0.59 * contact) * (1. - 0.44 * penumbra))
    });
    sweet(p);
}
use super::paper::{H, N, W};
use super::stage::{Camera, Set, V};
// The mould has a single recessed oval. Its relief is drawn in the plane
// of the stamp before projection onto the tilted surface of the candy.
fn impression() -> Art {
    let mut a = Art::new(340, 200);
    let wax = 0xffffff;
    // Galloping horse, its nearer and farther legs in different phases.
    a.egg(488., 323., 145., 51., -0.04, wax, 1.);
    a.egg(387., 318., 62., 54., -0.22, wax, 1.);
    a.egg(588., 312., 56., 63., 0.18, wax, 1.);
    a.poly(
        &[
            (545., 297.),
            (575., 247.),
            (613., 198.),
            (651., 185.),
            (676., 202.),
            (662., 227.),
            (654., 276.),
            (632., 339.),
            (593., 348.),
        ],
        wax,
    );
    a.poly(
        &[
            (634., 200.),
            (646., 166.),
            (660., 188.),
            (680., 170.),
            (678., 199.),
            (707., 232.),
            (733., 248.),
            (725., 268.),
            (702., 274.),
            (687., 261.),
            (642., 249.),
        ],
        wax,
    );
    a.poly(
        &[
            (345., 296.),
            (317., 277.),
            (279., 273.),
            (243., 293.),
            (214., 290.),
            (248., 308.),
            (221., 324.),
            (280., 314.),
            (313., 294.),
            (342., 315.),
        ],
        wax,
    );
    for leg in [
        [(373., 333.), (335., 380.), (272., 403.), (238., 397.)],
        [(412., 341.), (392., 385.), (416., 432.), (394., 455.)],
        [(568., 342.), (630., 374.), (669., 414.), (693., 415.)],
        [(609., 333.), (685., 316.), (750., 352.), (771., 350.)],
    ] {
        for (i, pair) in leg.windows(2).enumerate() {
            a.line(pair[0], pair[1], [28., 16., 12.][i], wax);
        }
        let (x, y) = leg[3];
        a.oval(x, y, 13., 8., wax);
    }
    // Rider with a swept plume and cloak.
    a.poly(
        &[
            (456., 282.),
            (471., 199.),
            (494., 169.),
            (530., 175.),
            (544., 211.),
            (528., 262.),
            (559., 284.),
            (546., 312.),
            (476., 290.),
        ],
        wax,
    );
    a.poly(
        &[
            (496., 188.),
            (464., 218.),
            (400., 237.),
            (362., 226.),
            (308., 240.),
            (347., 207.),
            (393., 201.),
            (446., 177.),
            (489., 172.),
        ],
        wax,
    );
    a.egg(515., 149., 28., 31., 0., wax, 1.);
    a.poly(
        &[(516., 134.), (555., 141.), (539., 163.), (519., 171.)],
        wax,
    );
    a.curve((508., 129.), (486., 75.), (451., 120.), 12., wax);
    a.poly(
        &[
            (489., 101.),
            (466., 97.),
            (433., 118.),
            (412., 116.),
            (441., 139.),
            (459., 130.),
        ],
        wax,
    );
    a.line((525., 191.), (552., 230.), 21., wax);
    a.line((552., 230.), (594., 222.), 15., wax);
    a.curve((583., 222.), (651., 296.), (714., 262.), 6., wax);
    a
}
fn sweet(p: &mut Art) {
    let die = impression();
    p.area(546., 280., 782., 451., |x, y, b| {
        let u = (x - 660.) * 0.97 - (y - 365.) * 0.24;
        let v = (x - 660.) * 0.24 + (y - 365.) * 0.97;
        let r = (u / 108.).hypot(v / 68.);
        if r > 1.015 {
            return b;
        }
        let a = (v / 68.).atan2(u / 108.);
        let glint = |q: f32, e: f32| (-q * q / (e * e)).exp();
        let top = (u / 105.).hypot((v + 15.) / 64.);
        let l = glint(top - 0.95, 0.13) * (0.52 + 0.28 * (a * 3.1).cos())
            + 0.4 * glint(top - 0.74, 0.036) * ease(0.4, 0.96, v / 59.);
        let mut sugar = grad(
            0x8c2118,
            0xff8114,
            0.7 - 0.42 * v / 68. + 0.112 * (u * 0.03 + v * 0.061).cos(),
        );
        let radius = (u / 79.).hypot((v + 7.) / 47.);
        let x = 505. + u * 4.99;
        let y = 285. + (v + 7.) * 5.31;
        let mark = (2. * die.at(x, y)[0]
            + die.at(x - 3., y)[0]
            + die.at(x + 3., y)[0]
            + die.at(x, y - 3.)[0]
            + die.at(x, y + 3.)[0])
            / 6.;
        sugar = mix(sugar, c(0xffbf48), l * 0.45);
        sugar = mix(sugar, c(0xffb345), ease(1., 0.945, radius) * 0.77);
        sugar = mix(sugar, c(0xa63614), glint(radius - 1., 0.035) * 0.72);
        sugar = mix(sugar, c(0xffdc86), glint(radius - 0.945, 0.03) * 0.74);
        sugar = mix(sugar, c(0x5d1b14), mark * 0.79 * ease(0.976, 0.92, radius));
        let reflected = glint((u + 55.) / 26., 1.) * glint((v + 47.) / 5., 1.);
        sugar = mix(sugar, c(0xffefd0), reflected * 0.8);
        let bevel = ease(0.73, 1., r) * ease(-0.18, 0.64, v / 68.);
        sugar = mix(sugar, c(0x5c1917), 0.76 * bevel);
        mix(b, sugar, ease(1.015, 0.989, r))
    });
}
fn project((x, y, z): V) -> V {
    (x, 392. + 0.68 * y - 0.733 * z, 400. + 0.733 * y + 0.68 * z)
}
pub(super) fn peel(p: &mut Art, t: f32, motion: &super::paper::Motion, base: &Art) {
    let pose = motion.at(t);
    // The shadow is cast by the same vertices as the sheet. High edges cast wider penumbrae.
    for (k, &(x, y, z)) in pose.iter().enumerate() {
        if k % 2 == 0 {
            p.glow(
                x + z * 0.32,
                392. + 0.68 * y + z * 0.13,
                30. + z * 0.32,
                22. + z * 0.24,
                0x38212a,
                0.51 / (1. + z * 0.018),
            )
        }
    }
    let mut sheet = Set::new(p, Camera::new(0., 0., 1., 0.));
    let mut points = [(0., 0., 0.); N];
    for i in 0..N {
        points[i] = project(pose[i])
    }
    for j in 0..H - 1 {
        for i in 0..W - 1 {
            let a = i + j * W;
            let b = a + 1;
            let d = a + W;
            let e = d + 1;
            let center = |q: usize| pose[q].2;
            let mut mid = project((
                (pose[a].0 + pose[b].0 + pose[d].0 + pose[e].0) * 0.25,
                (pose[a].1 + pose[b].1 + pose[d].1 + pose[e].1) * 0.25,
                (center(a) + center(b) + center(d) + center(e)) * 0.25
                    + 8. * (rnd(a as i32 * 41) - 0.5),
            ));
            mid.0 += (rnd(a as i32 * 53) - 0.5) * 7.;
            for (k, (l, r)) in [(a, b), (b, e), (e, d), (d, a)].into_iter().enumerate() {
                let v = points[l];
                let w = points[r];
                let ab = (w.0 - v.0, w.1 - v.1, w.2 - v.2);
                let ac = (mid.0 - v.0, mid.1 - v.1, mid.2 - v.2);
                let n = (
                    ab.1 * ac.2 - ab.2 * ac.1,
                    ab.2 * ac.0 - ab.0 * ac.2,
                    ab.0 * ac.1 - ab.1 * ac.0,
                );
                let len = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt().max(0.1);
                let light = (-0.44 * n.0 + 0.72 * n.1 - 0.54 * n.2) / len;
                let spec = ((-n.0 * 0.28 + n.1 * 0.55 - n.2 * 0.785) / len)
                    .max(0.)
                    .powi(32);
                let tint = 0.62 + 0.24 * light + 0.092 * (rnd((a * 5 + k) as i32) - 0.5);
                // Fine crinkles stay in material coordinates when the edge lifts.
                let tex = |pt: usize| ((pt % W) as f32, (pt / W) as f32);
                let (aa, bb) = tex(l);
                let (rr, ss) = tex(r);
                sheet.shade(v, w, mid, |u, q| {
                    let x = aa + (rr - aa) * u + (i as f32 + 0.5 - aa) * q;
                    let y = bb + (ss - bb) * u + (j as f32 + 0.5 - bb) * q;
                    let fold = (x * 3.48
                        + 1.9 * (y * 0.81 + x * 0.27).sin()
                        + 0.88 * (x * 4.4 - y * 2.7).sin())
                    .sin();
                    let glint = (x * 10.4 - 3.68 * y + 0.96 * (x * 6.8 + y * 5.7).sin()).sin();
                    let crimp = if x < 0.85 || x > 17.15 {
                        0.14 * (y * 19.).cos()
                    } else {
                        0.
                    };
                    // A two-colour screen print is embedded in the foil. The reverse
                    // shows the same registration with lower contrast.
                    let end = x.min(18. - x);
                    let border = y.min(12. - y);
                    let mut pigment = if end < 0.81 || (end - 1.42).abs() < 0.096 || border < 0.17 {
                        0xf6c566
                    } else if end < 2.1 {
                        0x236b67
                    } else {
                        0xb2193d
                    };
                    let dx = (x - 2.).rem_euclid(4.66) - 2.33;
                    let dy = (y + 1.8).rem_euclid(5.2) - 2.6;
                    let radius = dx.hypot(dy * 0.87);
                    let phi = (dy * 0.87).atan2(dx);
                    if end > 2.1 && border > 0.24 {
                        if radius < 1.17 + 0.38 * (phi * 6.).cos() {
                            pigment = 0xffe6aa;
                        }
                        if radius < 0.43 {
                            pigment = 0xf88625;
                        }
                        if (radius - 1.9).abs() < 0.054 {
                            pigment = 0xf6b05e;
                        }
                    }
                    let face = if n.2 > 0. { 0.14 } else { 0.025 };
                    let ink = mix(c(pigment), c(0xffdeb1), face + 0.21 * spec);
                    let sh = tint
                        + crimp
                        + 0.12 * fold
                        + 0.078 * glint
                        + 0.12 * (x * 1.52 + y * 0.32).sin();
                    mix(
                        mul(ink, sh),
                        c(0xffefd4),
                        0.37 * ease(0.91, 1., glint) * ease(-0.25, 0.84, fold) + 0.27 * spec,
                    )
                });
            }
        }
    }
    for i in [1, 2, W - 3, W - 2] {
        for j in 0..H - 1 {
            let f = points[j * W + i];
            let e = points[j * W + i + W];
            sheet.p.stroke(
                (f.0, f.1),
                (e.0, e.1),
                if i == 2 || i == W - 3 { 1.6 } else { 2.8 },
                0xf5c680,
                0.88,
            )
        }
    }
    // The pinned end can tuck under the sweet. Restore its cached front surface.
    p.area(546., 280., 782., 451., |x, y, b| {
        let u = (x - 660.) * 0.97 - (y - 365.) * 0.24;
        let v = (x - 660.) * 0.24 + (y - 365.) * 0.97;
        mix(
            b,
            base.at(x, y),
            ease(1.015, 0.989, (u / 108.).hypot(v / 68.)),
        )
    });
    for i in 0..26 {
        let q = (rnd(i) + t * 0.04).fract();
        let u = 245. + 485. * rnd(i + 467) - t * 12.;
        let v = q * 590.;
        p.glow(u, v, 3.8, 3.8, 0xfffbee, 0.72 * (q * PI).sin())
    }
}
