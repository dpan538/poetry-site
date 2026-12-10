//! The print on the left page is drawn at the same sampling pitch as the book.
use super::ink::*;
fn canal(p: &mut Art) {
    p.fade(0., 0., 1020., 350., 0xc3d3de, 0xfffcf8);
    p.glow(420., 110., 405., 238., 0xffffff, 0.77);
    // Whitewashed houses on the far bank, receding to a bend in the canal.
    for j in 0..10 {
        let q = j as f32;
        let x = 350. + q * 48. + q * q * 5.;
        let w = 53. + 10. * q;
        let h = 54. + q * 7. + rnd(j) * 52.;
        let y = 235. + q * 9. + rnd(j) * 6.;
        let eave = y - h;
        p.rect(x, eave, w, h, if j % 3 == 0 { 0xaeb4b6 } else { 0xe0dfda });
        p.rect(x, eave, w * 0.19, h, 0x89969b);
        p.poly(
            &[
                (x - 5., eave + 4.),
                (x + w * 0.18, eave - h * 0.25),
                (x + w * 0.76, eave - h * 0.28),
                (x + w + 8., eave - 3.),
            ],
            0x384553,
        );
        p.line((x - 6., eave + 4.), (x + w + 7., eave - 3.), 6., 0x273440);
        for k in 0..3 {
            let xx = x + w * (0.25 + k as f32 * 0.22);
            p.rect(xx, eave + h * 0.19, w * 0.13, h * 0.29, 0x3c4650);
            p.rect(xx + 2., eave + h * 0.19, 2., h * 0.29, 0x849292);
            p.rect(xx, y - h * 0.33, w * 0.14, h * 0.34, 0x31414a);
        }
        p.rect(x, y - 7., w, 11., 0x535f64);
        p.boxa(x, eave - h * 0.32, w, h * 1.32, 0xdae4ed, 0.54 - 0.045 * q);
    }
    for j in 0..5 {
        let x = 380. + j as f32 * 143.;
        let y = 242. + j as f32 * 17.;
        p.curve(
            (x, y),
            (x - 22., y - 91.),
            (x + 17., y - 204.),
            9. + j as f32 * 3.1,
            0x495450,
        );
        for n in 0..93 {
            let seed = n + 117 * j;
            let u = x + 129. * (rnd(seed) - 0.47);
            let v = y - 110. - 68. * hash(seed, 4);
            p.egg(u, v - 51., 36., 50., 0., 0x7d9679, 0.11);
            let len = 134. * hash(seed, 11);
            p.stroke((u, v - 63.), (u - 14., v + len - 55.), 1.8, 0x536e61, 0.6);
            for k in 0..14 {
                let t = k as f32 / 14.;
                p.egg(
                    u - 14. * t + 6. * (t * 7. + seed as f32).sin(),
                    v + t * len - 58.,
                    3.8,
                    11.,
                    0.21,
                    if seed % 3 == 0 { 0xb3ba77 } else { 0x758e62 },
                    0.66,
                );
            }
        }
    }
    let skyline = p.clone();
    p.all(|x, y, b| {
        let bank = 248. + (x - 380.) * 0.117;
        if y < bank {
            return b;
        }
        let ripple = noise(x * 0.011, y * 0.23) - 0.5;
        let refl = skyline.at(x + 16. * ripple, bank - (y - bank) * 0.82 + ripple * 31.);
        let blue = grad(0x82adb1, 0x3b6773, ease(285., 538., y));
        mix(blue, refl, 0.39 + 0.19 * ripple)
    });
    for i in 0..94 {
        let x = rnd(i) * 1020.;
        let y = 317. + hash(i, 34) * 191.;
        p.egg(x, y, 6. + rnd(i + 200) * 36., 1.4, 0., 0xcbe1e6, 0.59);
    }
    // A soft far focus, before the window, flowering twig and fur are exposed.
    let far = p.clone();
    p.all(|x, y, _| {
        let r = 4. + ease(330., 95., y) * 5.;
        let mut b = far.at(x, y);
        for j in 1..=15 {
            let (u, v) = rot(x, y, r * (j as f32 / 15.).sqrt(), j as f32 * 2.4);
            b = mix(b, far.at(u, v), 1. / (1. + j as f32));
        }
        mix(b, c(0xd6e0e6), 0.11 + 0.21 * ease(420., 122., y))
    });
    p.area(0., 0., 89., 600., |x, y, _| {
        let grain = noise(x * 0.45, y * 0.017);
        grad(
            0x1e1e28,
            0x865848,
            0.36 * grain + 0.46 * ease(4., 0., (x - 77.).abs()),
        )
    });
    p.area(0., 470., 1020., 600., |x, y, b| {
        let line = 530. - x * 0.051;
        if y < line {
            return b;
        }
        let stone = noise(x * 0.11, y * 0.23) + 0.4 * hash(x as i32, y as i32);
        grad(
            0x505465,
            0xe3dcd6,
            stone * 0.67 + 0.25 * ease(8., 1., y - line),
        )
    });
    p.glow(382., 510., 450., 67., 0x191320, 0.92);
    p.glow(802., 88., 335., 235., 0xf7fbff, 0.22);
}

fn plum(p: &mut Art) {
    for (j, (a, b, d, w)) in [
        ((55., -17.), (341., 103.), (748., -10.), 12.),
        ((171., 19.), (263., 156.), (531., 176.), 6.),
        ((218., 68.), (194., 171.), (91., 228.), 4.),
        ((410., 48.), (545., 131.), (677., 103.), 3.),
        ((333., 132.), (422., 106.), (468., 87.), 3.),
    ]
    .into_iter()
    .enumerate()
    {
        p.curve(a, b, d, w, 0x3c2938);
        for i in 0..16 {
            let seed = j as i32 * 49 + i;
            let u = 0.07 + 0.92 * rnd(seed);
            let v = 1. - u;
            let x = v * v * a.0 + 2. * u * v * b.0 + u * u * d.0;
            let y = v * v * a.1 + 2. * u * v * b.1 + u * u * d.1;
            let (x1, y1) = rot(x, y, 7. + hash(seed, 3) * 27., hash(seed, 6) * TAU);
            p.line((x, y), (x1, y1), 2., 0x68434a);
            let size = 3. + 12. * hash(seed, 9);
            p.egg(x1, y1, size, size, 0., 0xab3e58, 0.96);
            for n in 0..5 {
                let a = seed as f32 + n as f32 * TAU / 5.;
                let (u, v) = rot(x1, y1, size * 0.73, a);
                p.egg(
                    u,
                    v,
                    size * 0.82,
                    size * 0.58,
                    a,
                    if (seed + n) % 4 == 2 {
                        0xe390ac
                    } else {
                        0xffdae0
                    },
                    0.89,
                );
            }
            p.oval(x1, y1, size * 0.27, size * 0.27, 0xd58455);
        }
    }
}
fn tabby(p: &mut Art) {
    // Flank lit from the canal. Fine guard hairs break the rim, with dark
    // bands that follow the turn of the back towards the sleeping head.
    p.area(104., 205., 755., 560., |x, y, b| {
        let dx = (x - 427.) / 301.;
        let dy = (y - 390. + dx * 16.) / 163.;
        let q = 1. - dx * dx - dy * dy;
        let grain = hash((x * 1.6) as i32, (y * 1.7) as i32);
        if q < -0.07 {
            return b;
        }
        let z = q.max(0.).sqrt();
        let fur = noise(x * 0.18 + dy * 15., y * 0.59 + dx * 18.);
        let bend = dx * 22. + z * 4.4 + dy * 1.7 + noise(x * 0.04, y * 0.05) * 1.3;
        let stripe = ease(0.28, 1., bend.sin()) * ease(0.68, -0.65, dy + 0.46 * (dx * 31.).cos());
        let light = 0.46 + 0.33 * z - 0.45 * dy + 0.08 * dx;
        let orange = grad(0x532c23, 0xe2924b, light - 0.47 * stripe);
        let rim = ease(0.44, 0., z) * ease(0.2, -0.68, dy);
        let hair = mix(orange, c(0xffdfae), 0.66 * rim + 0.16 * grain);
        mix(
            b,
            mul(hair, 0.72 + 0.28 * fur + 0.22 * grain),
            ease(-0.02, 0.014, q + 0.064 * (grain - 0.5)),
        )
    });
    p.glow(342., 436., 227., 131., 0x3c1f1b, 0.8);
    // Ears, one behind the near cheek. The muzzle settles into the curled tail.
    for (a, b, d) in [
        ((128., 404.), (70., 316.), (229., 346.)),
        ((243., 321.), (367., 251.), (328., 380.)),
    ] {
        p.poly(&[a, b, d], 0x9c5e33);
        p.poly(
            &[
                (lerp(a.0, d.0, 0.16), a.1),
                (b.0 + (a.0 - b.0) * 0.13, b.1 + 18.),
                (d.0 - 16., d.1 + 14.),
            ],
            0x7d483d,
        );
        p.stroke(a, b, 6., 0xedb477, 0.9);
        p.stroke(b, d, 4., 0xffcc92, 0.89);
    }
    p.area(72., 279., 387., 563., |x, y, b| {
        let u = (x - 226.) / 131.;
        let v = (y - 422.) / 116.;
        let q = 1. - u * u - v * v;
        let g = hash(x as i32, y as i32);
        if q < -0.06 {
            return b;
        }
        let z = q.max(0.).sqrt();
        let crest = (u + 0.17 * v) * 16. + 0.5 * noise(x * 0.1, y * 0.21);
        let brow = ease(0.18, 0.97, crest.cos()) * ease(0.14, -0.47, v);
        let cheek = ease(0.33, 1., (v * 25. - u.abs() * 3. + g).sin()) * ease(0.43, 0.89, u.abs());
        let warmth = 0.39 + z * 0.55 - v * 0.19 - 0.38 * brow - 0.39 * cheek;
        let coat = grad(0x522d21, 0xe59956, warmth);
        let muzzle = ease(0.56, 0.19, (u.abs() - 0.20).hypot(v - 0.47));
        let nose = ease(0.19, 0.03, (u - 0.04).abs()) * ease(-0.27, 0.21, v);
        let cream = mix(coat, c(0xffddb4), muzzle * 0.87 + nose * 0.35);
        mix(
            b,
            mul(cream, 0.83 + 0.27 * g + 0.09 * noise(x * 0.35, y * 0.085)),
            ease(-0.022, 0.04, q + 0.069 * (g - 0.5)),
        )
    });
    for side in [-1., 1.] {
        let at = |x: f32, y: f32| (228. + side * x, y - side * 4.);
        p.curve(at(18., 441.), at(46., 455.), at(81., 425.), 5.1, 0x3e241e);
        p.curve(at(25., 447.), at(49., 457.), at(73., 437.), 2.3, 0xf5c891);
        for j in 0..5 {
            let u = j as f32;
            p.stroke(
                at(27., 475. + u * 4.),
                at(113. + u * 6., 456. + u * 16.),
                1.75,
                0xfff3d9,
                0.79,
            );
        }
    }
    p.poly(&[(211., 465.), (240., 464.), (227., 477.)], 0x995046);
    p.curve((225., 477.), (226., 493.), (243., 486.), 2.9, 0x56372e);
    p.curve((225., 477.), (223., 493.), (211., 487.), 2.9, 0x56372e);
    for j in 0..=153 {
        let u = j as f32 / 153.;
        let x = 686. - 394. * u + 53. * (u * PI).sin();
        let y = 416. + 97. * (u * 1.91).sin() + 25. * u;
        let r = 30. + 13. * (u * PI).sin();
        let band = (u * 32. + 0.43 * (u * 11.).sin()).sin();
        let hue = if u > 0.88 {
            0xe6b77f
        } else if band > 0.35 {
            0x95542e
        } else {
            0xc58046
        };
        p.egg(x, y, r * 0.84, r, 0., hue, 0.92);
        for k in 0..36 {
            let f = hash(j, k) * 2. - 1.;
            let a = x + (rnd(j * 40 + k) - 0.5) * r;
            p.stroke(
                (a, y + f * r),
                (a - 9., y + f * r + 1. - 3. * u),
                1.7,
                if f > 0.6 {
                    0x432428
                } else if k % 4 == 0 {
                    0xffedcc
                } else {
                    0xffbc73
                },
                0.18 + 0.45 * hash(k, j),
            );
        }
    }
}
// A single pen line, "Early Spring", with fine upstrokes and heavier downstrokes.
fn inscription(p: &mut Art) {
    let pen = |p: &mut Art, knots: &[Pt]| {
        for i in 0..knots.len() - 1 {
            let a = knots[i.saturating_sub(1)];
            let b = knots[i];
            let d = knots[i + 1];
            let e = knots[(i + 2).min(knots.len() - 1)];
            let sample = |t: f32| {
                let coord = |a: f32, b: f32, c: f32, d: f32| {
                    b + 0.5
                        * t
                        * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
                };
                let x = coord(a.0, b.0, d.0, e.0);
                let y = coord(a.1, b.1, d.1, e.1);
                (350. + x * 1.23 - y * 0.31, 525. + y * 1.18 - x * 0.02)
            };
            let mut last = sample(0.);
            for j in 1..=8 {
                let next = sample(j as f32 / 8.);
                p.stroke(
                    last,
                    next,
                    1.35 + 1.55 * ease(-0.2, 1.2, next.1 - last.1),
                    0x433941,
                    0.93,
                );
                last = next;
            }
        }
    };
    pen(
        p,
        &[
            (10., -23.),
            (26., -32.),
            (13., -36.),
            (-1., -26.),
            (3., -17.),
            (17., -17.),
            (6., -17.),
            (-6., -6.),
            (-3., 2.),
            (13., 2.),
            (30., -11.),
        ],
    );
    pen(
        p,
        &[
            (38., -9.),
            (33., -13.),
            (23., -5.),
            (24., 1.),
            (30., 0.),
            (38., -12.),
            (36., 0.),
            (43., -4.),
            (50., -15.),
            (48., -9.),
            (58., -11.),
            (58., -1.),
            (65., -3.),
            (76., -22.),
            (75., -33.),
            (66., -17.),
            (67., 0.),
            (75., -3.),
            (81., -14.),
            (80., -1.),
            (85., -1.),
            (95., -13.),
            (91., 11.),
            (82., 19.),
            (81., 13.),
            (102., -3.),
        ],
    );
    pen(
        p,
        &[
            (143., -25.),
            (155., -36.),
            (140., -37.),
            (124., -27.),
            (145., -11.),
            (141., 0.),
            (122., 4.),
            (114., 0.),
            (119., -6.),
            (139., -6.),
            (156., -13.),
            (151., 16.),
            (156., -5.),
            (166., -14.),
            (171., -9.),
            (164., 0.),
            (159., 0.),
            (172., -3.),
            (180., -15.),
            (179., -9.),
            (188., -11.),
            (188., 0.),
            (195., -4.),
            (201., -14.),
            (199., 0.),
            (209., -3.),
            (214., -13.),
            (212., 1.),
            (225., -13.),
            (227., 0.),
            (238., -6.),
        ],
    );
    pen(
        p,
        &[
            (251., -10.),
            (246., -14.),
            (237., -7.),
            (237., 0.),
            (244., -1.),
            (253., -13.),
            (247., 11.),
            (233., 19.),
            (235., 12.),
            (260., -2.),
            (282., -5.),
        ],
    );
    p.oval(603., 496., 1.9, 1.9, 0x433941);
}

pub(super) fn print(p: &mut Art) {
    let mut scene = Art::new(p.w, p.h);
    canal(&mut scene);
    plum(&mut scene);
    tabby(&mut scene);
    p.all(|x, y, _| {
        let paper = grad(0xfaf8ef, 0xe2dfd4, y / 680.);
        mul(
            paper,
            0.969 + 0.052 * hash(x as i32, y as i32) - 0.07 * ease(867., 1020., x),
        )
    });
    p.boxa(155., 58., 718., 426., 0x241e29, 0.17);
    p.boxa(153., 54., 718., 426., 0x241e29, 0.17);
    p.rect(150., 50., 720., 426., 0xfffefa);
    p.area(166., 66., 854., 461., |x, y, _| {
        let u = (x - 166.) / 688.;
        let v = (y - 66.) / 395.;
        let image = scene.at(u * 1020., v * 600.);
        let silver = 0.93 + 0.135 * hash((x * 1.57) as i32, y as i32)
            - 0.23 * ((u - 0.52).powi(2) + (v - 0.5).powi(2));
        mul(mix(image, c(0x606779), 0.065), silver)
    });
    inscription(p);
}
