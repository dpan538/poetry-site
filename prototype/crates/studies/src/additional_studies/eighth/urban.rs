use super::*;
// The bakery, bookshop and florist are behind the same plane of glass.
// Nothing in the display projects onto the sidewalk.
fn loaf(p: &mut Art, x: f32, y: f32, r: f32, a: f32) {
    let h = r * 0.51;
    p.egg(x, y + 2., r + 1., h + 1., a, 0x552f1d, 0.96);
    p.egg(x, y, r, h, a, 0xd18c45, 1.);
    p.egg(x - 1., y - 2., r * 0.84, h * 0.73, a, 0xf2b962, 0.77);
    for j in -1..=1 {
        let (u, v) = rot(x, y, j as f32 * r * 0.42, a);
        p.egg(u, v - 1., r * 0.078, h * 0.62, a + 0.43, 0x80462b, 0.87)
    }
}
fn display(p: &mut Art, x: f32) {
    if x == 0. {
        for j in 0..3 {
            let y = 64. + j as f32 * 36.;
            let mut u = 9.;
            for k in 0..20 {
                let w = 5. + hash(k, j) * 8.;
                if u + w > 177. {
                    break;
                }
                let h = 16. + hash(j, k + 8) * 15.;
                p.rect(
                    u,
                    y - h,
                    w,
                    h,
                    [0x925141, 0x9a8159, 0x597269, 0x9e9d86, 0x774845][(k + j * 3) as usize % 5],
                );
                p.boxa(u + 1., y - h + 4., w - 2., 2., 0xf5c584, 0.6);
                u += w + 1.;
            }
            p.fade(6., y, 173., 5., 0xa57954, 0x392d29);
        }
        return;
    }
    if x > 800. {
        p.fade(819., 119., 194., 19., 0x5e493a, 0x44332e);
        p.rect(819., 117., 194., 5., 0xb99163);
        p.poly(
            &[(819., 137.), (840., 122.), (1003., 122.), (1015., 137.)],
            0x896a50,
        );
        for (u, y, scale) in [
            (847., 130., 0.9),
            (955., 118., 1.16),
            (899., 135., 0.7),
            (997., 137., 0.68),
        ] {
            for j in 0..8 {
                let a = -2.45 + 1.79 * rnd(j + u as i32);
                let top = rot(u, y - 20. * scale, (26. + 31. * hash(j, 9)) * scale, a);
                p.line((u, y - 19. * scale), top, 1.8, 0x749359);
                leaf(p, top, 19. * scale, 6. * scale, a, 0x8caa63, 0x4a7357);
                if j % 2 == 0 {
                    p.oval(
                        top.0,
                        top.1,
                        5.,
                        5.,
                        if u < 920. { 0xe0b758 } else { 0xd47069 },
                    )
                }
            }
            p.poly(
                &[
                    (u - 17. * scale, y - 26. * scale),
                    (u + 17. * scale, y - 26. * scale),
                    (u + 12. * scale, y),
                    (u - 12. * scale, y),
                ],
                0x99583e,
            );
            p.rect(u - 19. * scale, y - 28. * scale, 38. * scale, 5., 0xb5865b)
        }
        p.rect(820., 137., 195., 6., 0x755537);
        return;
    }
    p.fade(226., 32., 543., 117., 0x382d2b, 0x846543);
    // Recessed wooden shelves, baguettes and proofed loaves.
    for j in 0..2 {
        let y = 67. + j as f32 * 24.;
        for k in 0..14 {
            let u = 254. + k as f32 * 28.;
            if (k + j * 4) % 6 != 0 {
                loaf(p, u, y - 7., 11. + 2. * hash(k, j), 0.1 * (rnd(k) - 0.5))
            }
        }
        p.fade(233., y, 408., 5., 0xa47950, 0x402b28);
    }
    p.fade(226., 104., 420., 43., 0x63442d, 0x392e2b);
    p.rect(225., 104., 418., 5., 0xc3a17b);
    for j in 0..8 {
        let x = 245. + j as f32 * 7.;
        p.egg(
            x,
            94. - rnd(j) * 7.,
            5.3,
            25.,
            (j as f32 - 4.) * 0.094,
            0xd29b50,
            1.,
        );
        for k in 0..3 {
            p.egg(x, 79. + k as f32 * 8., 4., 1.5, -0.4, 0xffdb94, 0.72)
        }
    }
    p.poly(
        &[(230., 102.), (310., 102.), (302., 136.), (239., 136.)],
        0x83532e,
    );
    for y in [103., 109., 115., 121., 127., 133.] {
        p.line((240., y), (302., y), 2., 0xb58549)
    }
    for j in 0..3 {
        let x = 330. + j as f32 * 101.;
        p.poly(
            &[(x, 128.), (x + 10., 111.), (x + 82., 111.), (x + 90., 128.)],
            0xc09a70,
        );
        p.rect(x, 128., 90., 6., 0x764728);
        for k in 0..3 {
            let u = x + 17. + k as f32 * 28.;
            if j == 1 {
                p.oval(u, 119., 12., 7., 0xa65828);
                p.oval(u, 116., 11., 6., 0xefba71);
                p.oval(u, 115., 6., 3., 0xb3452d)
            } else {
                loaf(
                    p,
                    u,
                    117. - rnd(k + j) * 4.,
                    if j == 0 { 15. } else { 13. },
                    (rnd(j + k) - 0.5) * 0.49,
                )
            }
        }
        let u = x + 55.;
        p.rect(u, 126., 21., 12., 0xeee2be);
        p.rect(u + 4., 130., 12., 2., 0x503b29);
        p.rect(u + 4., 134., 7., 1.3, 0x785440)
    }
    p.rect(228., 140., 419., 9., 0x916547);
    // Glass entry with a brass pull, clear of the racks.
    p.fade(651., 30., 110., 120., 0x1e302d, 0x49625b);
    for u in [650., 756.] {
        p.rect(u, 32., 9., 119., 0x342821)
    }
    p.rect(659., 126., 97., 9., 0x614539);
    p.line((673., 92.), (673., 119.), 4., 0xdaa962);
    p.stroke((687., 82.), (707., 66.), 1.8, 0xac9f87, 0.91);
    p.stroke((727., 82.), (707., 66.), 1.8, 0xac9f87, 0.91);
    p.rect(686., 81., 42., 17., 0x87331e);
    p.text(692., 85., "OPEN", 1.94, 0xefe9ce);
    for u in [279., 427., 586.] {
        p.line((u, 32.), (u, 56.), 2.2, 0x211c1a);
        p.poly(
            &[(u - 18., 65.), (u - 7., 52.), (u + 7., 52.), (u + 18., 65.)],
            0x254437,
        );
        p.oval(u, 65., 18., 4., 0xc8ac71)
    }
}
pub(super) fn street(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x71423a, 0x382d34);
    for j in 0..12 {
        for i in -1..17 {
            p.boxa(
                64. * i as f32 + (j % 2) as f32 * 32.,
                j as f32 * 14.,
                62.,
                12.,
                [0xc57a52, 0xa15942, 0x914838][i32::rem_euclid(i + j, 3) as usize],
                0.66,
            )
        }
    }
    for (x, w) in [(0., 185.), (219., 557.), (810., 211.)] {
        p.rect(x, 14., w, 149., 0x133436);
        p.fade(x + 9., 22., w - 18., 127., 0x142a37, 0x4a7473);
        display(p, x);
        p.area(x + 6., 35., x + w - 5., 150., |u, v, b| {
            let shine = ease(21., 0., (u + 0.39 * v).rem_euclid(149.));
            mix(
                mul(b, 0.76),
                grad(0x5d9fa0, 0x9fc8be, shine),
                0.18 + 0.1 * shine + 0.075 * noise(u * 0.027, v * 0.024),
            )
        });
        let posts = if x == 219. { 4 } else { 2 };
        let span = if x == 219. { 425. } else { w - 6. };
        for j in 0..=posts {
            let u = x + span * j as f32 / posts as f32;
            p.rect(u, 16., 6., 135., 0x122929);
            p.rect(u + 1., 36., 1.6, 112., 0x41544b)
        }
        p.rect(x, 151., w, 9., 0x936a45);
        p.veil(
            &[(x, 0.), (x + w, 0.), (x + w - 8., 36.), (x + 9., 36.)],
            0x143f38,
            0.99,
        );
        for k in 0..(w / 29.) as i32 {
            let u = x + 29. * k as f32;
            p.veil(
                &[(u, 0.), (u + 14., 0.), (u + 21., 35.), (u + 9., 35.)],
                0x72886a,
                0.69,
            )
        }
    }
    p.fade(0., 163., 1020., 119., 0xb29887, 0xddb491);
    for j in 0..3 {
        let y = 162. + j as f32 * 39.;
        p.rect(0., y, 1020., 1.4, 0x826d65);
        for i in 0..16 {
            let x = i as f32 * 73.;
            p.line((x, y), (x + (x - 510.) * 0.007, y + 39.), 1.3, 0x856856)
        }
    }
    p.fade(0., 275., 1020., 325., 0x233141, 0x565260);
    p.rect(0., 269., 1020., 6., 0xffdba8);
    p.rect(0., 274., 1020., 7., 0x574440);
    for x in [0., 658.] {
        p.rect(x, 418., 365., 3., 0xd8ae6b);
        p.rect(x, 426., 365., 3., 0xd8ae6b)
    }
    for j in 0..10 {
        let y = 288. + j as f32 * 31.;
        let a = 111. + (y - 288.) * 0.075;
        p.veil(
            &[
                (510. - a, y),
                (510. + a, y),
                (511. + a, y + 16.),
                (509. - a, y + 16.),
            ],
            0xf3e7d8,
            0.84,
        )
    }
    p.rect(654., 290., 7., 117., 0xe9dbcf);
    p.rect(359., 438., 7., 136., 0xe9dbcf);
    p.veil(
        &[(0., 160.), (361., 160.), (960., 600.), (530., 600.)],
        0x1e203c,
        0.29,
    );
    grain(p, 0.17)
}
// The planted foot stays at its last world-space landing position for
// half a stride. Distance, rather than a timer, drives both legs.
pub(super) fn gait(distance: f32, stride: f32, side: f32) -> (f32, f32) {
    let u = (distance / stride + if side < 0. { 0.5 } else { 0. }).rem_euclid(1.);
    let swing = ((u - 0.5) * 2.).clamp(0., 1.);
    let advance = ease(0., 1., swing);
    (stride * (0.25 + advance - u), (PI * swing).sin().max(0.))
}
fn person(
    p: &mut Art,
    x: f32,
    y: f32,
    co: u32,
    distance: f32,
    s: f32,
    speed: f32,
    angle: f32,
    id: usize,
) {
    let (dx, dy) = angle.sin_cos();
    let stride = 39. + (id % 3) as f32 * 2.1;
    let swing = (TAU * distance / stride).cos() * speed;
    let bob = -(1.1 - 0.79 * dx.abs()) * (TAU * distance / stride * 2.).cos() * speed;
    let a = |side: f32, forward: f32, h: f32| {
        (
            x + s * side * dy + forward * dx,
            y - s * side * dx * 0.56 + forward * dy - h * s,
        )
    };
    p.egg(x + 15. * s, y - 3., 26. * s, 5. * s, -0.19, 0x241e36, 0.38);
    for k in [-1., 1.] {
        let (r, lift) = gait(distance, stride, k);
        let foot = a(k * 4., r * speed, lift * (4.1 - 1.9 * dx.abs()) * speed);
        let knee = a(
            k * 4.,
            r * speed * 0.58 + lift * 6. * speed,
            11. + speed * 1.25 * lift,
        );
        p.line(a(k * 4., 0., 20. + bob), knee, 5.7 * s, 0x35323b);
        p.line(knee, foot, 4.7 * s, 0x242331);
        p.line(
            foot,
            (foot.0 + dx * 4., foot.1 + dy * 3.),
            4. * s,
            if id % 2 == 0 { 0x191c23 } else { 0xe0d5bc },
        );
    }
    let center = a(swing * 0.56, 1., 30. + bob);
    p.egg(
        center.0,
        center.1,
        (10. - dx.abs() * 2.) * s,
        14. * s,
        0.037 * swing,
        co,
        1.,
    );
    for k in [-1., 1.] {
        let hand = a(k * 10., -k * swing * 7. + 2., 15. + bob + swing.abs() * 1.4);
        let elbow = a(k * 10., -k * swing * 5. - 2., 23. + bob);
        p.line(a(k * 7., 0., 37. + bob), elbow, 5.6 * s, co);
        p.line(elbow, hand, 4.7 * s, co);
        p.oval(hand.0, hand.1, 2.4 * s, 2.6 * s, 0xc28361);
        if k > 0. && id % 3 == 0 {
            p.line(hand, (hand.0, hand.1 + 6.), 1.6, 0x241b1e);
            p.egg(hand.0, hand.1 + 8., 5. * s, 6. * s, 0.14, 0x9c6138, 1.)
        }
    }
    let (u, v) = a(swing * 0.45, 2., 43. + bob * 0.48);
    p.oval(u, v, 7. * s, 8. * s, 0xc58664);
    p.egg(
        u - 1.6 * dx,
        v - 3. * s,
        7.8 * s,
        6.6 * s,
        0.,
        [0x332220, 0x41231d, 0x211c23, 0x582f1c, 0x7d6455, 0x211d23][id],
        1.,
    );
    p.egg(u - 3., v - 5. * s, 4. * s, 2. * s, -0.3, 0xffdc92, 0.33)
}
fn car(p: &mut Art, x: f32, y: f32, s: f32, co: u32, brake: f32) {
    let a = |u: f32, v: f32| (x + s * u, y + v);
    p.egg(x + 12., y + 17., 107., 44., 0., 0x0c1421, 0.61);
    for u in [-61., 60.] {
        p.oval(x + u, y + 31., 14., 14., 0x14141a);
        p.oval(x + u, y + 31., 8., 8., 0x8c8282)
    }
    p.poly(
        &[
            a(-91., -27.),
            a(78., -28.),
            a(96., -18.),
            a(96., 24.),
            a(85., 36.),
            a(-89., 37.),
            a(-97., 20.),
            a(-97., -17.),
        ],
        co,
    );
    p.boxa(x - 94., y + 19., 188., 18., 0x191426, 0.39);
    p.poly(
        &[
            a(-70., -26.),
            a(-37., -44.),
            a(34., -44.),
            a(63., -21.),
            a(62., 19.),
            a(-72., 19.),
        ],
        0x132b39,
    );
    p.poly(
        &[a(30., -40.), a(59., -20.), a(59., 10.), a(30., 2.)],
        0x578497,
    );
    p.poly(&[a(-47., -42.), a(31., -42.), a(31., 3.), a(-47., 3.)], co);
    p.stroke(a(-43., -39.), a(29., -39.), 3., 0xfff7ca, 0.68);
    for u in [-45., -8., 29.] {
        p.line(a(u, 3.), a(u + 4., 20.), 3., co)
    }
    for v in [-16., 18.] {
        let (r, h) = a(91., v);
        p.oval(r, h, 4., 7., 0xfff2ae);
        p.glow(r, h, 23., 14., 0xffe6a3, 0.57);
        let (j, k) = a(-93., v);
        p.oval(j, k, 4., 6., 0xea3923);
        p.glow(j, k, 19., 14., 0xff2e0c, brake)
    }
}
pub(super) fn cross(p: &mut Art, _: &Art, t: f32) {
    let light = ease(4.4, 7.8, t);
    p.area(226., 36., 643., 149., |x, y, b| {
        let u = (x - 219.).rem_euclid(106.25);
        if u < 6. {
            return b;
        }
        let mut intensity = 0.;
        for lamp in [279., 427., 586.] {
            let d = (x - lamp).abs();
            let cone = ease(85., 9., d - 0.21 * (y - 62.));
            intensity += cone * ease(44., 80., y) * ease(167., 113., y);
        }
        let a = light * intensity;
        mix(
            [
                b[0] * (1. + 0.51 * a),
                b[1] * (1. + 0.31 * a),
                b[2] * (1. + 0.09 * a),
            ],
            c(0xfbbc75),
            0.12 * a,
        )
    });
    for x in [279., 427., 586.] {
        p.egg(x, 65., 17., 4., 0., 0xffe6a3, 0.95 * light);
        p.glow(x, 70., 33., 22., 0xffbc69, 0.23 * light)
    }
    let reflection = ease(2.8, 3.98, t) * (1. - ease(4.4, 8., t));
    p.egg(499., 116., 8., 9., 0., 0x152027, 0.8 * reflection);
    p.egg(499., 136., 13., 15., 0., 0x5d2731, 0.82 * reflection);
    for s in [-1., 1.] {
        p.stroke(
            (499. + s * 9., 129.),
            (499. + s * 14., 147.),
            4.,
            0x482733,
            0.84 * reflection,
        )
    }
    p.stroke((465., 46.), (428., 148.), 9., 0xf4f5c5, 0.07);
    for j in 0..2 {
        let s = if j == 0 { 1. } else { -1. };
        let y = if j == 0 { 503. } else { 348. };
        let t0 = t - j as f32 * 0.7;
        car(
            p,
            510. + s * (t0 - 1.6) * 254.,
            y,
            s,
            if j == 0 { 0x968579 } else { 0x8d2832 },
            0.,
        );
        for k in 0..3 {
            let d = (6.3 + k as f32 * 0.5 - t0).max(0.);
            let x = 510. + s * (-269. - k as f32 * 218. - d * d * 13.);
            if (x - 510.).abs() < 640. {
                car(
                    p,
                    x,
                    y,
                    s,
                    [0xe6a12b, 0x356275, 0xbd4230, 0xa8babc][(k + j) as usize],
                    ease(3., 6., t0),
                )
            }
        }
    }
    let go = ease(9.92, 10., t);
    p.line((650., 259.), (650., 139.), 6., 0x243139);
    p.rect(627., 116., 46., 60., 0x14252a);
    p.rect(632., 121., 36., 49., 0x081416);
    if go < 0.5 {
        for j in 0..4 {
            p.line(
                (642. + j as f32 * 5., 147.),
                (642. + j as f32 * 5., 130. + (j as f32 - 1.).abs() * 3.),
                3.8,
                0xff4933,
            )
        }
        p.oval(650., 150., 10., 10., 0xff4821);
        p.line((641., 153.), (636., 144.), 5., 0xff5731);
        p.glow(650., 143., 56., 58., 0xff3012, 0.33)
    } else {
        p.oval(654., 130., 4., 4., 0x8fffc6);
        path(
            p,
            &[(641., 158.), (650., 146.), (658., 159.)],
            4.,
            0x6fffba,
            1.,
        );
        p.line((650., 147.), (652., 136.), 5., 0x83ffb9);
        p.line((641., 142.), (658., 140.), 3., 0x92ffd2);
        p.glow(651., 144., 48., 53., 0x19fd94, 0.36)
    }
    for (i, (x, y, co)) in [
        (499., 232., 0x9c4337),
        (548., 236., 0xf6be47),
        (439., 248., 0x263e56),
        (585., 256., 0x368c7d),
        (483., 259., 0xe9d9cc),
        (531., 265., 0xb22d29),
    ]
    .into_iter()
    .enumerate()
    {
        let j = i as f32;
        let approach = 3.9 + j * 0.63 - t;
        let walk = t - 10. - (268. - y) * 0.023 - rnd(i as i32) * 0.27;
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let ramp = |v: f32| {
            if v < 0. {
                0.
            } else if v < 0.4 {
                1.25 * v * v
            } else {
                v - 0.2
            }
        };
        let remaining = ramp(approach) * (55. + j * 2.);
        let travel = ramp(walk) * (75. + j * 2.7);
        let turn = ease(-0.08, 0.53, -approach);
        let u = x - sign * remaining + (x - 510.) * 0.00054 * travel;
        let v = y + travel;
        let amp = ease(0., 0.39, approach.max(walk));
        let phase = travel - remaining + hash(i as i32, 11) * 42.;
        person(
            p,
            u,
            v,
            co,
            phase,
            1. + (v - 262.) * 0.001,
            amp,
            (1. - turn) * sign * PI * 0.5,
            i,
        )
    }
    for side in [0., 1.] {
        let x = side * 1020.;
        let dir = 1. - side * 2.;
        p.curve(
            (x, 611.),
            (x + dir * 94., 384.),
            (x + dir * (244. - 75. * side), 356. + 79. * side),
            8.,
            0x1c3427,
        );
        for j in 0..56 {
            let j = j + 71 * side as i32;
            let v = rnd(j) * (1.14 - 0.31 * side);
            let u = x + dir * (v * 249. + hash(j, 8) * 91. - 53.);
            let y = 605. - v * 225. + 52. * (j as f32 * 3.1).cos() + 4. * (t * 1.6 + v * 5.).sin();
            // Petioles meet the quadratic main stem at a fixed material point.
            let f = (v / 1.14).min(1.);
            let a = 1. - f;
            let root = (
                x + dir * (2. * a * f * 94. + f * f * (244. - 75. * side)),
                611. * a * a + 2. * a * f * 384. + f * f * (356. + 79. * side),
            );
            p.line(root, (u, y), 2.6, 0x34523b);
            leaf(
                p,
                (u, y),
                45. + rnd(j + 9) * 61.,
                12. + rnd(j) * 17.,
                -1.5 + dir * (hash(j, 16) - 0.5) * 3. + 0.07 * (t * 2. + v * 3.).sin(),
                [0x428256, 0x355844, 0x7d994d][j as usize % 3],
                0x173b38,
            );
            if j % 7 == 1 {
                for h in 0..5 {
                    let a = h as f32 * 1.257;
                    let (r, k) = rot(u, y, 11., a);
                    p.egg(r, k, 13., 8., a, 0xe95247, 0.96)
                }
                p.oval(u, y, 4., 4., 0xfcd27a)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stance_foot_is_stationary() {
        for x in 0..20 {
            let (r, h) = gait(x as f32, 40., 1.);
            assert!((x as f32 + r - 10.).abs() < 0.001);
            assert_eq!(h, 0.);
        }
    }
}
