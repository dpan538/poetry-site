use super::*;
pub(super) fn savanna(p: &mut Art) {
    p.all(|x, y, _| {
        // Diffuse sky with a low, curved cloud bank near the horizon.
        let z = y - 39. * noise(x * 0.0041, 12.) - 11. * noise(x * 0.019, 6.);
        let f = 0.51 * noise(x * 0.008 + z * 0.007, z * 0.012)
            + 0.28 * noise(x * 0.021, z * 0.024)
            + 0.14 * noise(x * 0.048, z * 0.037)
            + 0.07 * noise(x * 0.087, z * 0.092);
        let sky = mix(
            grad(0x383659, 0xff8672, y / 279.),
            c(0xffda97),
            ease(149., 320., y) * 0.87,
        );
        let h = 316. - 52. * noise(x * 0.004, 18.) - 16. * noise(x * 0.017, 11.);
        if y < h {
            mix(
                sky,
                c(0xedb095),
                ease(0.3, 0.72, f) * ease(76., 197., y) * 0.39,
            )
        } else {
            grad(0x533548, 0xd99054, (y - h) / 59.)
        }
    });
    p.glow(226., 213., 216., 171., 0xffca70, 0.53);
    p.oval(226., 213., 45., 45., 0xffe6a3);
    p.fade(0., 305., 1020., 295., 0xe9a951, 0x46242a);
    for (x, y, s) in [
        (816., 332., 1.),
        (912., 319., 0.55),
        (69., 324., 0.7),
        (655., 316., 0.32),
    ] {
        let a = |u: f32, v: f32| (x + s * u, y + s * v);
        p.poly(
            &[
                a(-11., 0.),
                a(4., -73.),
                a(-8., -117.),
                a(5., -111.),
                a(15., -64.),
                a(5., 0.),
            ],
            0x281f2e,
        );
        for j in 0..28 {
            let u = (rnd(j) - 0.5) * 252.;
            let v = -144. + 0.0024 * u * u + hash(j, 8) * 27.;
            p.curve(a(7., -56.), a(u * 0.5, -89.), a(u, v), s * 3., 0x352331);
            let (r, h) = a(u, v);
            p.egg(
                r,
                h,
                (19. + rnd(j + 15) * 23.) * s,
                (8. + hash(j, 11) * 15.) * s,
                0.05,
                0x30212c,
                0.95,
            )
        }
    }
    for i in 0..8000 {
        let x = rnd(i) * 1020.;
        let y = 310. + hash(i, 8) * 290.;
        let h = 2. + (y - 310.) * 0.116 * rnd(i + 5);
        p.stroke(
            (x, y),
            (x + h * 0.49, y - h),
            1. + rnd(i + 8) * 1.6,
            [0xffd57a, 0x5a3031, 0xc27133, 0x7d4230][i as usize % 4],
            0.46,
        )
    }
    grain(p, 0.14)
}
fn zebra(p: &mut Art, x: f32, y: f32, s: f32, t: f32) {
    let bend = (t * 1.65).sin() * 6. + 11. * ease(4., 6., t) * ease(9., 7., t);
    let a = |u: f32, v: f32| (x + s * u, y + s * v);
    p.egg(x - 39. * s, y, 157. * s, 12. * s, 0., 0x351e2a, 0.56);
    for (n, u, k) in [
        (0, -56., -73.),
        (1, 63., 91.),
        (2, -74., -91.),
        (3, 46., 31.),
    ] {
        let h = if n < 2 { 0x47363b } else { 0x241e29 };
        let m = (u + k) * 0.5 + if u < 0. { 13. } else { -8. };
        p.poly(
            &[
                a(u - 17., -110.),
                a(u + 15., -111.),
                a(m + 6., -58.),
                a(k + 4., -10.),
                a(k + 9., -1.),
                a(k - 6., -1.),
                a(m - 7., -53.),
            ],
            h,
        );
        for j in 0..9 {
            let f = j as f32 / 9.;
            let z = if f < 0.5 {
                lerp(u, m, f * 2.)
            } else {
                lerp(m, k, (f - 0.5) * 2.)
            };
            p.line(
                a(z - 5., -96. + 86. * f),
                a(z + 4., -94. + 86. * f),
                s * 4.,
                if n < 2 { 0xa47a5f } else { 0xe7be8c },
            )
        }
    }
    p.curve(
        a(-92., -142.),
        a(-128., -111.),
        a(-122. + 15. * t.sin(), -61.),
        4. * s,
        0x2d1f24,
    );
    p.egg(
        x + (-122. + 15. * t.sin()) * s,
        y - 62. * s,
        5. * s,
        16. * s,
        -0.28,
        0x201c24,
        1.,
    );
    p.area(
        x - 105. * s,
        y - 174. * s,
        x + 111. * s,
        y - 65. * s,
        |r, h, b| {
            let u = (r - x) / s;
            let v = (h - y) / s;
            let d = ((u + 6.) / 94.).hypot((v + 121. - 5. * (u * 0.037).cos()) / 45.);
            if d > 1. {
                return b;
            }
            let l = if u < -35. {
                // Oblique haunch stripes turn into the upper leg.
                u * 0.318
                    + (v + 128.) * 0.129
                    + 0.0038 * (v + 135.).powi(2)
                    + 0.41 * (u * 0.14 - v * 0.056).sin()
            } else {
                u * 0.42 + (v + 135.) * 0.047 + (v * 0.066 + u * 0.026).sin() * 1.34
            };
            mul(
                grad(0x211c28, 0xffe5b3, ease(-0.22, 0.13, l.sin())),
                0.67 + 0.35 * ease(-80., -152., v),
            )
        },
    );
    for j in 0..26 {
        let f = j as f32 / 26.;
        let h = -151. + (78. - bend) * f;
        p.line(
            a(76. + 92. * f, h),
            a(78. + 92. * f, h - 9. - rnd(j) * 5.),
            3. * s,
            0x211c28,
        );
    }
    let head = a(166., -47. - bend);
    let shoulder = a(71., -134.);
    p.line(shoulder, head, 35. * s, 0x271d29);
    p.poly(
        &[
            a(50., -103.),
            a(85., -155.),
            a(169., -70. - bend),
            a(154., -31. - bend),
        ],
        0x241b29,
    );
    for j in 0..10 {
        let f = j as f32 / 10.;
        p.line(
            a(76. + 92. * f, -149. + (77. - bend) * f),
            a(60. + 93. * f, -108. + (76. - bend) * f),
            (7. - 3. * f) * s,
            0xf5d6a5,
        )
    }
    p.egg(head.0, head.1, 36. * s, 16. * s, 1.08, 0xebc99a, 1.);
    for j in -2..2 {
        let u = j as f32 * 7.;
        p.line(
            a(158. + u * 0.56, -46. + u - bend),
            a(177. + u * 0.56, -55. + u - bend),
            3.7 * s,
            0x231e26,
        )
    }
    p.egg(
        head.0 + 14. * s,
        head.1 + 24. * s,
        13. * s,
        11. * s,
        0.95,
        0x1e1a22,
        1.,
    );
    p.oval(head.0 + 7. * s, head.1 - 9. * s, 3. * s, 3. * s, 0x130f16);
    p.egg(
        head.0 + 3. * s,
        head.1 - 31. * s,
        4. * s,
        14. * s,
        0.33,
        0x2e2024,
        1.,
    )
}
pub(super) fn mirror(p: &mut Art, base: &Art, t: f32) {
    let q = ease(3.9, 11.9, t);
    // A chipped edge enters from the top. Two short secondary fractures meet
    // the same contour used to refract the image, so no radial screen wipe.
    let upper: [Pt; 12] = [
        (490., -2.),
        (520., 69.),
        (533., 87.),
        (594., 161.),
        (605., 191.),
        (630., 207.),
        (710., 197.),
        (736., 205.),
        (856., 185.),
        (899., 159.),
        (930., 163.),
        (1023., 119.),
    ];
    let lower = [
        (630., 207.),
        (602., 269.),
        (610., 298.),
        (588., 329.),
        (573., 398.),
        (521., 453.),
        (515., 512.),
        (472., 601.),
    ];
    let side = [
        (610., 298.),
        (687., 302.),
        (734., 323.),
        (761., 319.),
        (884., 362.),
        (923., 360.),
        (1022., 424.),
    ];
    let eval = |pts: &[Pt], x: f32, flip: bool| {
        for seg in pts.windows(2) {
            let ((a, b), (c, d)) = (seg[0], seg[1]);
            if flip && x <= d {
                return lerp(a, c, ((x - b) / (d - b)).clamp(0., 1.));
            }
            if !flip && x <= c {
                return lerp(b, d, ((x - a) / (c - a)).clamp(0., 1.));
            }
        }
        0.
    };
    let cutoff: Vec<_> = (0..=1020).map(|i| eval(&upper, i as f32, false)).collect();
    let crack = |u: f32, v: f32| u > 490. && v < cutoff[u as usize];
    p.area(463., 0., 1020., 600., |u, v, b| {
        if crack(u, v) {
            return base.at(u - q * 38., v + 34. * q);
        }
        if v <= 207. || u < eval(&lower, v, true) {
            return b;
        }
        let s = if v > eval(&side, u, false) { -1. } else { 1. };
        mul(
            base.at(1019. - (1019. - u - q * s * 19.).abs(), v + q * s * 19.),
            1. + q * s * 0.12,
        )
    });
    zebra(p, 552. - q * 17., 376., 0.5, t + 1.);
    zebra(p, 297. - q * 30., 475., 1.14, t);
    let eye = ease(8.6, 12.8, t);
    if eye > 0. {
        p.area(490., 0., 1020., 262., |u, v, b| {
            if !crack(u, v) {
                return b;
            }
            let dx = u - 785. + (1. - eye) * 105.;
            let dy = v - 107. + dx * 0.09;
            let k = 1. - (dx / 131.).powi(2);
            let iris = (dx + 14.).hypot(dy + 4.);
            let mut col = grad(0x291e34, 0xbc6c55, ease(-63., 111., dy));
            if k > 0. && dy > -57. * k && dy < 43. * k {
                col = grad(0xffd896, 0x784c46, (dy / 53.).abs() + dx.abs() * 0.002);
                if iris < 52. {
                    col = grad(
                        0x113641,
                        0x65b09b,
                        0.14 + 0.37 * noise(dx * 0.35, dy * 0.36)
                            + dy * 0.008
                            + 0.22 * ((dy + 4.).atan2(dx + 14.) * 77. + iris * 0.045).sin(),
                    )
                }
                if iris < 26. {
                    col = c(0x160f22)
                }
            } else if (dy + k * 57.).abs() < 8. && k > 0. {
                col = c(0x191326)
            }
            let crease = dy + 74. * k;
            let lid = ease(4., 0., crease.abs()) * ease(-0.2, 0.7, k);
            col = mul(
                col,
                (1. - 0.56 * lid) * (0.83 + 0.17 * noise(u * 0.15, v * 0.11)),
            );
            mix(b, col, eye * 0.84)
        });
        let a = 771. - (1. - eye) * 105.;
        for j in 0..4 {
            p.stroke(
                (a, 103.),
                rot(a, 103., if j % 2 == 0 { 9. } else { 16. }, j as f32 * 1.571),
                2.,
                0xfff9d1,
                eye,
            )
        }
        p.glow(a, 103., 23., 23., 0xffdc8e, eye * 0.85)
    }
    for (branch, seam) in [
        &upper[..],
        &lower[..],
        &side[..],
        &[
            (605., 191.),
            (565., 177.),
            (530., 191.),
            (484., 185.),
            (418., 209.),
            (377., 199.),
            (320., 214.),
            (278., 207.),
        ],
        &[(736., 205.), (767., 172.), (779., 141.)],
        &[
            (588., 329.),
            (567., 338.),
            (531., 367.),
            (487., 383.),
            (468., 416.),
            (393., 458.),
        ],
        &[
            (530., 191.),
            (496., 142.),
            (473., 133.),
            (452., 92.),
            (419., 68.),
        ],
        &[(734., 323.), (771., 292.), (778., 266.), (813., 239.)],
        &[(899., 159.), (930., 103.), (976., 75.), (995., 26.)],
        &[(884., 362.), (888., 396.), (927., 453.)],
    ]
    .into_iter()
    .enumerate()
    {
        for (idx, seg) in seam.windows(2).enumerate() {
            let (a, b) = (seg[0], seg[1]);
            let l = 0.08 + q * (0.82 + 0.10 * ease(106., 0., (a.0 - 370. - (t - 4.) * 68.).abs()));
            let main = if branch < 3 { 1. } else { 0.41 };
            let w = main * (6. + 5.5 * hash(idx as i32, branch as i32 + 17));
            let (ax, ay) = (b.0 - a.0, b.1 - a.1);
            let d = ax.hypot(ay).max(0.001);
            let n = (-ay / d, ax / d);
            let mut last = a;
            for k in 1..=12 {
                let f = k as f32 / 12.;
                let pt = (
                    lerp(a.0, b.0, f),
                    lerp(a.1, b.1, f) + 1.85 * (hash(k, idx as i32) - 0.5) * (PI * f).sin(),
                );
                let e = w * (0.59 + 0.46 * (PI * f).sin());
                let off = |p: Pt, k: f32| (p.0 + n.0 * e * k, p.1 + n.1 * e * k);
                p.stroke(last, pt, e, 0x211c29, l * 0.93);
                p.stroke(off(last, -0.39), off(pt, -0.39), e * 0.34, 0xffddb4, l);
                p.stroke(off(last, 0.49), off(pt, 0.49), e * 0.26, 0xd4e7ef, l * 0.86);
                last = pt;
            }
            if idx % 2 == 0 {
                p.veil(
                    &[
                        a,
                        (a.0 + n.0 * w, a.1 + n.1 * w),
                        (lerp(a.0, b.0, 0.38), lerp(a.1, b.1, 0.38)),
                    ],
                    0xd4e7ed,
                    l * 0.61,
                )
            }
        }
    }
    for i in 0..475 {
        let u = rnd(i) * 1060. - 20.;
        let v = 498. + hash(i, 17) * 127.;
        let l = 18. + rnd(i + 879) * 76.;
        let w = (t * 2.7 - u * 0.017).sin();
        let tip = (u + l * (0.32 + 0.17 * w), v - l);
        p.line(
            (u, v),
            tip,
            1.9,
            [0xcd7b37, 0xfab94f, 0x532634, 0x873626][i as usize % 4],
        );
        if i % 3 == 0 {
            p.egg(tip.0, tip.1, 2.6, 13., 0.32 + 0.17 * w, 0xf5c566, 0.78)
        }
    }
}
