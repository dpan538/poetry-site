use super::*;
// forward is measured from the backrest towards the table. All the joints,
// including the hidden rear feet, use the table's ground plane and vanishing point.
fn seat(p: &mut Art, project: impl Fn(f32, f32, f32) -> Pt, scale: f32, chair: bool) {
    let frame = |p: &mut Art, a: Pt, b: Pt, w: f32| {
        p.line(a, b, w * scale, 0x513d2a);
        p.stroke(
            (a.0 - scale, a.1),
            (b.0 - scale, b.1),
            w * scale * 0.57,
            0xa28658,
            0.95,
        );
    };
    let foot = |u, d| project(u, 0., d);
    for d in [23., -23.] {
        for u in [-23., 23.] {
            let a = foot(u, d);
            p.egg(a.0, a.1, 5. * scale, 1.8 * scale, 0., 0x3a2b21, 0.66);
            frame(p, a, project(u * 0.87, 68., d * 0.87), 6.5);
        }
        frame(p, project(-22., 25., d), project(22., 25., d), 4.);
    }
    for u in [-22., 22.] {
        frame(p, project(u, 29., -23.), project(u, 29., 23.), 4.);
    }
    if chair {
        let surface = [(-28., -25.), (28., -25.), (28., 25.), (-28., 25.)];
        p.poly(&surface.map(|(u, d)| project(u, 69., d)), 0xa78555);
        for j in -11..=11 {
            let d = j as f32 * 2.;
            p.stroke(
                project(-26., 69., d),
                project(26., 69., d),
                1.1 * scale,
                0x624a31,
                0.7,
            );
        }
        for k in 0..4 {
            let (u, d) = surface[k];
            let (v, e) = surface[(k + 1) % 4];
            frame(p, project(u, 68., d), project(v, 68., e), 5.);
        }
    } else {
        let rim = |h| {
            (0..32)
                .map(|j| {
                    let a = j as f32 * TAU / 32.;
                    project(29. * a.cos(), h, 29. * a.sin())
                })
                .collect::<Vec<_>>()
        };
        p.poly(&rim(65.), 0x62432e);
        p.poly(&rim(70.), 0xac855a);
        for j in [-13., -5., 3., 16.] {
            let half = (27_f32.powi(2) - j * j).sqrt();
            p.stroke(
                project(-half, 70., j),
                project(half, 70., j),
                1.,
                0x735338,
                0.43,
            );
        }
    }
}
fn chair_back(p: &mut Art, project: &impl Fn(f32, f32, f32) -> Pt, scale: f32) {
    let frame = |p: &mut Art, a: Pt, b: Pt, w: f32| {
        p.line(a, b, w * scale, 0x513d2a);
        p.stroke(
            (a.0 - scale, a.1),
            (b.0 - scale, b.1),
            w * scale * 0.57,
            0xa28658,
            0.95,
        );
    };
    // The sitter faces the table. The back leans slightly towards the aisle.
    for u in [-24., 24.] {
        frame(p, project(u, 65., -22.), project(u, 142., -34.), 6.7);
    }
    for i in -2..=2 {
        let u = i as f32 * 7.4;
        frame(p, project(u, 108., -29.), project(u, 138., -33.), 3.2);
    }
    for (h, d) in [(108., -29.), (141., -34.)] {
        frame(p, project(-25., h, d), project(25., h, d), 6.5);
    }
}
#[path = "canopy.rs"]
mod canopy;
#[path = "diners.rs"]
mod diners;
#[path = "foot.rs"]
mod foot;
#[path = "passerby.rs"]
mod passerby;
#[path = "sun.rs"]
mod sun;
#[path = "walk.rs"]
mod walk;
pub(in crate::scene::additional_studies) use walk::Walk;
pub(super) use sun::Sun;

// Muted work clothes under the same daylight as the plaster, wood and tile.
fn coat(seed: i32) -> Color {
    let dye = [0x575e60, 0x646052, 0x695951, 0x4a5758, 0x63585b, 0x626658];
    mul(
        c(dye[seed.rem_euclid(dye.len() as i32) as usize]),
        0.87 + 0.21 * hash(seed, 24),
    )
}

fn layer(p: &mut Art, depth: &mut [f32], z: f32, draw: impl FnOnce(&mut Art)) {
    let before = p.px.clone();
    draw(p);
    for (i, &col) in p.px.iter().enumerate() {
        if col != before[i] {
            depth[i] = z
        }
    }
}
fn exterior(p: &mut Art) {
    // Limewash worn back to brick, a patched drainpipe and a painted address tile.
    p.all(|x, y, _| {
        let stain = 0.44 * noise(x * 0.016, y * 0.012)
            + 0.23 * noise(x * 0.044, y * 0.039)
            + 0.18 * noise(x * 0.115, y * 0.189)
            + 0.15 * hash(x as i32, y as i32);
        let wear = stain + 0.4 * ease(290., 511., y) + 0.18 * ease(47., 0., (x - 108.).abs());
        let brick = ((x + ((y / 24.) as i32 % 2) as f32 * 42.) / 87.).floor();
        let lime = grad(0x9d8166, 0xf5ebca, stain);
        let grout = ease(4., 1., (y + stain * 3.).rem_euclid(24.)).max(ease(
            5.,
            1.,
            (x + ((y / 24.) as i32 % 2) as f32 * 42. + stain * 4.).rem_euclid(87.),
        ));
        let red = grad(
            0x754533,
            0xce8755,
            hash(brick as i32, (y / 24.) as i32) * 0.65 + stain * 0.35,
        );
        mix(lime, mix(red, c(0xa89880), grout), ease(0.77, 0.85, wear))
    });
    for x in [98., 892.] {
        p.rect(x, 0., 30., 510., 0x302621);
        p.area(x, 0., x + 27., 507., |u, v, _| {
            let a = u - x;
            let n = noise(u * 0.32, v * 0.016);
            grad(
                0x263936,
                0x62847b,
                n * 0.7 + 0.41 * ease(4., 0., (a - 4.).abs()) + 0.25 * noise(u * 0.17, v * 0.087),
            )
        });
        p.rect(x + 26., 0., 5., 506., 0x182424);
        for y in [96., 264., 449.] {
            p.oval(x + 11., y, 3., 3., 0x313331);
            p.oval(x + 10., y, 1.3, 1.4, 0xe3c599)
        }
    }
    p.rect(81., 0., 858., 67., 0x292a25);
    for j in 0..6 {
        let y = 10. * j as f32;
        p.fade(81., y, 858., 10., 0x64594c, 0x373c36)
    }
    p.rect(69., 55., 882., 13., 0x273431);
    p.rect(70., 56., 882., 2., 0xbb9871);
    for x in [167., 822.] {
        p.line((x, 0.), (x, 57.), 5., 0x1c2a26)
    }
    for i in 0..4 {
        p.curve(
            (0., -13. + i as f32 * 9.),
            (192., 72. + rnd(i) * 19.),
            (421., -18.),
            2. + rnd(i) * 3.,
            0x262524,
        )
    }
    p.line((29., 0.), (29., 516.), 23., 0x483e33);
    p.line((25., 0.), (25., 511.), 16., 0x787665);
    p.line((20., 0.), (20., 510.), 3., 0xc3b192);
    for y in [89., 346., 463.] {
        p.fade(10., y, 36., 13., 0xaca98b, 0x383c34)
    }
    p.rect(937., 103., 62., 41., 0x335365);
    p.rect(940., 105., 56., 36., 0xf1edcf);
    p.rect(942., 107., 52., 32., 0x285473);
    p.text(953., 112., "27", 4.6, 0xffefd7);
    couplets(p);
    p.fade(0., 512., 1020., 88., 0x67665c, 0xb5ab93);
    for (j, (y, h)) in [(512., 19.), (531., 28.), (559., 38.), (597., 49.)]
        .into_iter()
        .enumerate()
    {
        let mut x = -21. - rnd(j as i32) * 113.;
        while x < 1020. {
            let w = 113. + hash(x as i32, j as i32) * 106.;
            p.poly(
                &[
                    (x, y),
                    (x + w - 3., y),
                    (x + w - 3. + (x + w - 510.) * 0.044, y + h - 2.),
                    (x + (x - 510.) * 0.044, y + h - 2.),
                ],
                0x928979,
            );
            p.stroke((x, y + 1.), (x + w - 3., y + 1.), 1.3, 0xe7d2ab, 0.67);
            x += w
        }
    }
    p.fade(89., 504., 843., 16., 0xd2c4ac, 0x5d5547);
    p.rect(99., 505., 821., 3., 0x584d40);
    p.area(0., 510., 1020., 600., |x, y, b| {
        mul(
            b,
            0.7 + 0.43 * noise(x * 0.063, y * 0.16) + 0.21 * hash(x as i32, y as i32),
        )
    })
}
// A small typeset specimen, 25×25 coverage values per character in reading
// order. Snap the couplet to the ink grid so the fine horizontals survive.
const TYPE: &[u8; 22 * 625] = include_bytes!("shop-type.bin");
fn lettering(p: &mut Art, index: usize, cx: f32, cy: f32, size: f32, ink: u32) {
    let a = &TYPE[index * 625..(index + 1) * 625];
    let unit = p.unit;
    let x = ((cx - size * 0.5) / p.unit).round() * p.unit;
    let y = ((cy - size * 0.5) / p.unit).round() * p.unit;
    p.area(x, y, x + size, y + size, |u, v, b| {
        // Area-sample the type when the strip is narrow, keeping the actual
        // strokes intact while letting them soften naturally at this distance.
        let mut cover = 0.;
        for dx in [-0.375, -0.125, 0.125, 0.375] {
            for dy in [-0.375, -0.125, 0.125, 0.375] {
                let i = ((u + dx * unit - x) * 25. / size).floor() as i32;
                let j = ((v + dy * unit - y) * 25. / size).floor() as i32;
                if (0..25).contains(&i) && (0..25).contains(&j) {
                    cover += a[(j * 25 + i) as usize] as f32 / (16. * 255.);
                }
            }
        }
        mix(b, c(ink), cover)
    })
}
fn couplets(p: &mut Art) {
    // Right 一碗家乡味, left 满堂故里情. Thin paper hugs the rough plaster;
    // a slight fade and small losses along the bottom edge expose its surface.
    for (x, y, start) in [(945., 210., 0), (75., 208.8, 5)] {
        let w = 24.;
        let h = 124.;
        p.area(
            x - w * 0.5 - 1.,
            y - 1.,
            x + w * 0.5 + 1.,
            y + h + 1.,
            |u, v, wall| {
                let pos = (v - y) / h;
                let side = (u - x - 0.43 * (pos - 0.5)).abs();
                let fiber = noise(u * 0.31, v * 0.17);
                let edge = (w * 0.5 - side).min(v - y).min(y + h - v);
                let tear = 1.45 * fiber * ease(0.82, 1., pos);
                let amount = ease(-0.6, 0.9, edge - tear);
                let dye = grad(0x904839, 0xb46850, 0.35 + 0.37 * fiber + 0.22 * pos);
                mix(
                    wall,
                    mix(dye, wall, 0.14 + 0.13 * (1. - ease(0.0, 1.8, edge))),
                    amount,
                )
            },
        );
        for j in 0..5 {
            lettering(p, start + j, x, y + 16. + j as f32 * 23., 18.8, 0x543d32)
        }
    }
}
fn kitchen(p: &mut Art) {
    // A tiled splashback behind the cooking line, plaster above.
    for j in 0..5 {
        for k in 0..9 {
            p.boxa(
                430. + k as f32 * 47.,
                207. + j as f32 * 24.,
                45.,
                22.,
                if (j + k) % 3 == 0 { 0xaeb9ae } else { 0xd7d3b9 },
                0.73,
            )
        }
    }
    p.fade(222., 129., 163., 190., 0x291e1b, 0x513530);
    p.fade(214., 123., 179., 9., 0x8c6245, 0x402c22);
    for x in [220., 379.] {
        p.fade(x, 128., 8., 186., 0x74503a, 0x40251c)
    }
    for y in [185., 245., 305.] {
        for j in 0..3 {
            let x = 252. + j as f32 * 49.;
            for k in 0..(2 + (rnd(y as i32 + j) * 4.) as i32) {
                let v = y - 4. - k as f32 * 6.6;
                p.oval(x, v, 10., 3., 0x74746b);
                p.poly(
                    &[
                        (x - 21., v - 14.),
                        (x + 21., v - 14.),
                        (x + 10., v),
                        (x - 10., v),
                    ],
                    0xccc6a9,
                );
                p.oval(x, v - 14., 21., 3.8, 0xe6e1ca);
                p.oval(x, v - 14., 17., 2.8, 0x626e69);
                p.arc(x, v - 12., 19., 3., 0., PI, 2.1, 0x304966)
            }
        }
        p.fade(218., y, 174., 8., 0xbe8050, 0x45251e)
    }
    // A compact enamel clock with an offset rim shadow.
    let (cx, cy) = (554., 160.);
    p.egg(cx + 4., cy + 5., 33., 34., 0., 0x502e20, 0.48);
    for (r, ink) in [(33., 0x35312b), (30., 0x768077), (27., 0xd3c6a9)] {
        p.oval(cx, cy, r, r, ink)
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        p.line(rot(cx, cy, 25., a), rot(cx, cy, 21., a), 2.2, 0x302022)
    }
    p.line((402., 140.), (454., 140.), 4., 0x765034);
    p.fade(404., 142., 49., 60., 0xded7c1, 0xb8ab91);
    p.rect(404., 142., 49., 11., 0x8b3328);
    p.text(414., 161., "16", 4., 0x8d2a22);
    for i in 0..3 {
        p.rect(411., 187. + i as f32 * 4., 33., 1.5, 0x786052)
    }
    // A darkened flue and enamel utensils on the back rail.
    p.fade(694., 99., 49., 73., 0x525451, 0x666456);
    p.poly(
        &[(678., 154.), (757., 154.), (814., 191.), (621., 191.)],
        0x51534c,
    );
    p.fade(622., 190., 194., 10., 0x95978b, 0x2d3536);
    p.line((478., 180.), (525., 180.), 3., 0x4f4739);
    for i in 0..3 {
        let x = 482. + i as f32 * 16.;
        p.arc(x, 182., 5., 7., PI, TAU, 2., 0x30281e);
        p.line(
            (x + 5., 182.),
            (x - 3., 234. + i as f32 * 11.),
            3.,
            0x53412e,
        );
        p.oval(x - 4., 236. + i as f32 * 11., 8., 12., 0x5a5a50);
        p.arc(
            x - 4.,
            236. + i as f32 * 11.,
            8.,
            12.,
            0.5,
            PI,
            2.,
            0xd2cbb4,
        )
    }
}
fn counter(p: &mut Art) {
    // Recessed kickboard runs continuously to the tile plane at y=506.
    p.fade(479., 486., 322., 20., 0x332c26, 0x544d42);
    p.rect(479., 502., 322., 4., 0x362f28);
    p.fade(475., 335., 330., 157., 0x4c3026, 0x745641);
    for x in [486., 585., 688.] {
        p.rect(x, 351., 91., 127., 0x51281e);
        p.fade(x + 4., 355., 83., 119., 0x533527, 0x825339);
        p.oval(x + 46., 371., 4., 3., 0xc89953)
    }
    p.poly(
        &[(456., 321.), (463., 312.), (783., 312.), (822., 321.)],
        0x987e60,
    );
    p.fade(462., 323., 353., 16., 0xedbb78, 0x643726);
    p.rect(456., 321., 366., 4., 0x271f1c);
    for i in 0..20 {
        p.line(
            (519. + rnd(i) * 19., 306.),
            (515. + hash(i, 9) * 26., 252. + rnd(i + 22) * 11.),
            2.3,
            0x803e22,
        )
    }
    p.fade(512., 284., 31., 36., 0x6e3526, 0x421f20);
    for x in [660., 790.] {
        p.arc(x, 271., 18., 10., 0., TAU, 5., 0x222020)
    }
    p.fade(649., 307., 153., 14., 0x57534b, 0x202c2e);
    p.rect(651., 310., 149., 3., 0x292c30);
    p.oval(727., 312., 65., 6., 0x221b1d);
    p.oval(777., 317., 6., 4., 0x928775);
    p.area(660., 257., 790., 314., |x, y, _| {
        let u = (x - 660.) / 130.;
        let f = 0.3
            + 0.27 * (u * 11.).sin()
            + 0.48 * ease(0.08, 0., (u - 0.21).abs())
            + 0.4 * ease(0.1, 0., (u - 0.73).abs());
        grad(0x2d3031, 0xd4c0a3, f + (y - 275.) * 0.003)
    });
    p.oval(725., 257., 66., 9., 0x2d3433);
    p.oval(725., 254., 65., 8., 0xe9c69a);
    p.oval(725., 252., 56., 7., 0x7e877e);
    p.rect(711., 242., 27., 7., 0x352625);
    p.line((663., 260.), (786., 260.), 2., 0xffdda1);

    // A tea towel on the serving ledge and a stack of saucers beside the pot.
    for j in 0..4 {
        let v = 319. - j as f32 * 5.;
        p.oval(625., v, 21., 5., 0x728177);
        p.oval(625., v - 2., 22., 4., 0xede2c9);
        p.oval(625., v - 2., 16., 2., 0x968876);
    }
    for j in 0..7 {
        let x = 575. + j as f32 * 4.;
        p.line(
            (x, 316.),
            (x - 4., 378. + rnd(j) * 7.),
            5.,
            if j % 3 == 0 { 0x989d91 } else { 0xb7af94 },
        )
    }
    for y in [263., 307., 312.] {
        p.stroke((662., y), (788., y), 1.5, 0xf8ebd3, 0.36)
    }
    p.oval(725., 246., 14., 4., 0x3c3530);
}
// Project the range separately from the rear wall. Both its feet and the
// dining furniture use y=506 on the same floor plane.
fn install_range(p: &mut Art, depth: &mut [f32]) {
    let scale = 0.59;
    let range_z = (1. / scale - 1.) / 0.32;
    let foot_y = 252. + 254. * scale;
    let left = 510. + (479. - 510.) * scale;
    let right = 510. + (801. - 510.) * scale;
    p.area(
        left - 6.,
        foot_y - 1.,
        right + 6.,
        foot_y + 6.,
        |x, y, b| {
            let contact = ease(left - 5., left + 2., x)
                * ease(right + 5., right - 2., x)
                * ease(foot_y + 6., foot_y, y);
            mul(b, 1. - 0.42 * contact)
        },
    );
    let mut dark = Art::new(782, 460);
    let mut light = dark.clone();
    light.px.fill([1.; 3]);
    counter(&mut dark);
    counter(&mut light);
    let (unit, w) = (p.unit, p.w);
    p.area(475., 238., 702., foot_y + unit, |x, y, b| {
        let u = 510. + (x - 510.) / scale;
        let v = 252. + (y - 252.) / scale;
        let ink = dark.at(u, v);
        let transmission = (light.at(u, v)[0] - ink[0]).clamp(0., 1.);
        if transmission > 0.9999 {
            return b;
        }
        let i = (y / unit) as usize * w + (x / unit) as usize;
        if transmission < 0.5 {
            depth[i] = range_z;
        }
        let grain = 0.89 + 0.08 * noise(u * 0.067, v * 0.19);
        std::array::from_fn(|c| ink[c] * grain + b[c] * transmission)
    });
}
fn settings(p: &mut Art, x: f32, y: f32, s: f32) {
    for (i, col) in [0x6a2b17, 0x732f1e, 0xefe1c7].into_iter().enumerate() {
        let u = x + i as f32 * 21. * s;
        let h = if i < 2 { 26. * s } else { 15. * s };
        p.egg(u + 5. * s, y, 13. * s, 3. * s, 0., 0x302119, 0.68);
        p.fade(u - 8. * s, y - h, 16. * s, h, col, 0x41201b);
        p.line(
            (u - 5. * s, y - h + 2. * s),
            (u - 5. * s, y - 3. * s),
            2. * s,
            0xd69260,
        );
        if i < 2 {
            p.rect(u - 4. * s, y - h - 8. * s, 8. * s, 9. * s, 0x422421);
            p.rect(
                u - 5. * s,
                y - h - 10. * s,
                11. * s,
                5. * s,
                if i == 0 { 0xa23a26 } else { 0x2a2520 },
            );
            p.boxa(u - 8. * s, y - h * 0.69, 16. * s, h * 0.37, 0xf2daac, 0.82)
        } else {
            p.oval(u, y - h, 9. * s, 3. * s, 0xffe6c6);
            p.oval(u, y - h, 7. * s, 2. * s, 0xad281a);
            p.line(
                (u + 2., y - h),
                (u + 14. * s, y - h - 10. * s),
                2.6 * s,
                0x977154,
            )
        }
    }
}
fn table_point(cx: f32, s: f32, u: f32, h: f32, z: f32) -> Pt {
    let k = s / (1. + s * z * 0.24);
    (510. + (cx + u - 510.) * k, 252. + (254. - h) * k)
}
fn dining(p: &mut Art, cx: f32, s: f32, front: bool, worn: bool) {
    // All four feet project from the same floor plane. The tabletop and
    // rear stretcher recede to the same vanishing point as the grout.
    let f = |u, h, z| table_point(cx, s, u, h, z);
    let (x, y) = f(0., 0., 0.36);
    p.egg(x, y, 132. * s, 24. * s, -0.05, 0x1e1a19, 0.68);
    for z in [1., 0.] {
        for u in [-92., 92.] {
            let a = f(u, 0., z);
            let b = f(u, 118., z);
            p.line(a, b, 13. * s, 0x42241b);
            p.line((a.0 - 3. * s, a.1), (b.0 - 3. * s, b.1), 4. * s, 0x95623c);
        }
        p.line(f(-92., 31., z), f(92., 31., z), 6. * s, 0x69391e)
    }
    let top = [
        f(-108., 132., 0.),
        f(108., 132., 0.),
        f(108., 132., 1.),
        f(-108., 132., 1.),
    ];
    let tone = if cx < 510. { 0x936a49 } else { 0x826245 };
    p.poly(&top, tone);
    for i in 0..49 {
        let d = rnd(i) * 0.97;
        let lo = hash(i, 8) * 178. - 102.;
        p.stroke(
            f(lo, 132., d),
            f((lo + 12. + hash(i, 13) * 81.).min(105.), 132., d + 0.009),
            1.2,
            if i % 3 == 0 { 0x553322 } else { 0xfbd29f },
            0.23,
        )
    }
    p.poly(
        &[top[0], top[1], f(108., 115., 0.), f(-108., 115., 0.)],
        0x5c3c28,
    );
    p.line(top[0], top[1], 3.7 * s, 0x926c4a);
    if worn {
        // Diners rest their wrists near the lip. The two pale patches follow
        // the tabletop into perspective, including its narrow front edge.
        let field = |u: f32, d: f32| {
            let left = ((u + 55.) / 44.).powi(2) + ((d - 0.12) / 0.43).powi(2);
            let right = ((u - 47.) / 36.).powi(2) + ((d - 0.10) / 0.36).powi(2);
            ease(1.4, 0.04, left.min(right))
        };
        p.area(
            top[0].0.min(top[3].0),
            top[2].1,
            top[1].0.max(top[2].0),
            top[0].1 + 3. * s,
            |x, y, b| {
                let k = ((y - 252.) / 122.).min(s);
                let u = (x - 510.) / k + 510. - cx;
                let d = (1. / k - 1. / s) / 0.24;
                if u.abs() >= 108. || !(0. ..=1.001).contains(&d) {
                    return b;
                }
                let rub = field(u, d) * (0.47 + 0.48 * noise(u * 0.057 + cx, d * 12.));
                mix(b, grad(0x98724d, 0xcfb186, noise(u * 0.015, d * 59.)), rub)
            },
        );
    }
    // Polish worn through at the lip and faint bowl rings in the varnish.
    for j in 0..(if worn { 48 } else { 8 }) {
        let u = -107. + rnd(j + cx as i32) * 203.;
        let y = 131. - hash(j, 3) * 4.;
        p.stroke(
            f(u, y, 0.),
            f((u + 2. + 15. * rnd(j)).min(107.), y - 0.6, 0.),
            1.8,
            0xdebd8d,
            0.51,
        );
    }
    for j in 0..(if worn { 4 } else { 1 }) {
        let u = hash(j, cx as i32) * 149. - 75.;
        let (x, y) = f(u, 132., 0.21 + 0.46 * rnd(j));
        p.egg(x, y, 22. * s, 4. * s, 0., 0x5a3620, 0.26);
        p.egg(x, y, 19. * s, 3. * s, 0., tone, 0.63)
    }
    let sign = if cx > 510. { 1. } else { -1. };
    let back = if sign < 0. { 0.63 } else { 0.84 };
    let (u, v) = f(sign * if front { 56. } else { 38. }, 133., back);
    settings(p, u - 17. * s, v, s * 0.85);
    let (u, v) = f(
        -sign * if sign > 0. { 41. } else { 67. },
        133.,
        if front { 0.70 } else { 0.39 },
    );
    p.egg(u + 5., v, 21. * s, 3. * s, 0., 0x4c3527, 0.54);
    p.fade(
        u - 16. * s,
        v - 17. * s,
        32. * s,
        17. * s,
        0xc0ad8e,
        0xa59376,
    );
    p.egg(u + 2., v - 16. * s, 8. * s, 2., 0., 0x5d4837, 1.);
    p.poly(
        &[
            (u - 5. * s, v - 16. * s),
            (u - 9. * s, v - 26. * s),
            (u + 8. * s, v - 22. * s),
            (u + 5. * s, v - 16. * s),
        ],
        0xd3c2a8,
    );
    if front && sign > 0. {
        let (x, y) = f(8., 134., 0.31);
        p.egg(x + 4., y, 14., 3., 0., 0x402b24, 0.55);
        p.fade(x - 9., y - 17., 18., 17., 0xb1b5a2, 0x8c8a77);
        p.oval(x, y - 17., 10., 3., 0xefe7ce);
        p.oval(x, y - 17., 8., 2., 0x606259);
        p.arc(x + 9., y - 9., 5., 6., -PI * 0.5, PI * 0.5, 2., 0xc3bdae);
    }
}

// Seat backs are nearer the camera than the seated person's shoulders.
fn near_seats(p: &mut Art, depth: &mut [f32], cx: f32, s: f32, front: bool, worn: bool) {
    let sign = (cx - 510.).signum();
    for offset in [-52., 51.] {
        let chair = front && offset * sign > 0.;
        let (sn, cs) = (if chair { -sign * 0.12 } else { 0. }).sin_cos();
        let d = if chair { -0.35 } else { -0.19 };
        let z = (1. / s - 1.) / 0.32 + 0.75 * d;
        let project = |across: f32, h: f32, forward: f32| {
            table_point(
                cx,
                s,
                offset + across * cs + forward * sn,
                h,
                d + (forward * cs - across * sn) / 175.,
            )
        };
        layer(p, depth, z + 0.045, |p| seat(p, &project, s, chair));
        if chair {
            layer(p, depth, z - 0.13, |p| {
                chair_back(p, &project, s);
                if worn {
                    for (a, b) in [(-23., -8.), (-6., 3.), (8., 22.)] {
                        p.stroke(
                            project(a, 142., -34.),
                            project(b, 142., -34.),
                            3.8 * s,
                            0xd2bc8e,
                            0.83,
                        );
                    }
                }
            });
        }
    }
}
fn garnish(p: &mut Art) {
    p.fade(233., 278., 158., 98., 0x4b3629, 0x453731);
    p.boxa(233., 287., 158., 11., 0x231e1a, 0.61);
    for i in 0..8 {
        p.line(
            (240. + i as f32 * 20., 284.),
            (240. + i as f32 * 20., 375.),
            1.8,
            0x886047,
        )
    }
    p.poly(
        &[(230., 278.), (389., 278.), (399., 262.), (249., 262.)],
        0x8e8369,
    );
    p.fade(230., 277., 160., 7., 0xb29b6d, 0x413426);
    for i in 0..4 {
        let x = 258. + i as f32 * 34.;
        p.fade(x - 14., 259., 29., 14., 0xc0ad8e, 0x58544b);
        p.oval(x, 259., 15., 5., 0xcfc1a6);
        p.oval(x, 259., 13., 4., 0x41332d);
        for k in 0..27 {
            let (u, v) = rot(x, 0., rnd(k).sqrt() * 12., k as f32 * 2.4);
            p.oval(
                u,
                258. + v * 0.32,
                1.9,
                1.4,
                [0x80a542, 0xc23a1d, 0xc58b3b, 0xf6e3aa][i as usize],
            )
        }
        p.line((x + 3., 257.), (x + 10., 244.), 2.3, 0xc8cec3)
    }
    {
        let x = 265.;
        for j in 0..9 {
            p.line(
                (x, 229.),
                (x - 12. + rnd(j) * 22., 202. + hash(j, 1) * 8.),
                2.3,
                0xd1a66e,
            )
        }
        p.fade(x - 12., 218., 24., 32., 0x924127, 0x532c20)
    }
    for i in 0..4 {
        let y = 249. - i as f32 * 6.;
        p.oval(353., y, 23., 6., 0xbab9a5);
        p.oval(353., y - 2., 22., 4., 0xe0dbca)
    }
    p.rect(230., 250., 166., 4., 0x725336);
    p.boxa(238., 254., 152., 18., 0x547b76, 0.13);
    p.stroke((303., 255.), (295., 271.), 3., 0xe9f3dd, 0.36);
    for x in [237., 391.] {
        p.line((x, 250.), (x, 275.), 4., 0x48413a)
    }
}
// Paint in wall coordinates. A menu and an old river print get the
// same foreshortening as the dado, including their lower edges.
fn wall_details(p: &mut Art) {
    // Four tobacco-stained paper slips, read right to left.
    let mut menu = Art::new(340, 200);
    menu.fade(0., 0., 1020., 600., 0x4b3224, 0x38291e);
    for j in 0..4 {
        let x = 781. - j as f32 * 250.;
        let y = 21. + rnd(j) * 18.;
        menu.fade(x, y, 202., 524. - rnd(j) * 23., 0xcdb47e, 0xab8b60);
        menu.boxa(x + 12., y + 10., 178., 472., 0xf1dfbc, 0.36);
        menu.oval(x + 101., y + 14., 8., 6., 0x452a18);
        for n in 0..3 {
            lettering(
                &mut menu,
                10 + j as usize * 3 + n,
                x + 101.,
                y + 87. + n as f32 * 126.,
                118.,
                0x352a21,
            )
        }
        menu.text(
            x + 58.,
            y + 409.,
            [" 6", "12", " 8", "15"][j as usize],
            14.,
            0x832e21,
        );
    }
    let mut print = Art::new(306, 180);
    print.px.fill(c(0x533627));
    print.rect(26., 29., 968., 542., 0xb69769);
    print.area(57., 62., 962., 536., |x, y, _| {
        let bank = 294. + 38. * noise(0.008 * x, 3.);
        let ridge = 203. + 102. * noise(0.005 * x, 1.) - 73. * noise(0.014 * x, 2.);
        let tree = bank - 69. * noise(0.041 * x, 3.);
        if y > bank {
            grad(
                0xb4b399,
                0x627674,
                0.52 * noise(0.008 * x, 0.23 * y) + 0.44 * ease(290., 536., y),
            )
        } else if y > tree {
            c(0x3e5548)
        } else if y > ridge {
            grad(0x5c7168, 0xbdc1a7, noise(0.006 * x, 0.01 * y))
        } else {
            grad(0x9caea1, 0xe3c691, y / 300.)
        }
    });
    print.oval(695., 169., 45., 45., 0xc5623b);
    print.poly(
        &[(393., 412.), (620., 404.), (578., 434.), (439., 433.)],
        0x3c3931,
    );
    print.line((504., 413.), (504., 217.), 8., 0x574536);
    print.poly(&[(510., 226.), (510., 385.), (605., 380.)], 0xeee0ba);
    for (side, x0, x1, y0, y1, art) in [
        (-1., 167., 267., 151., 229., &print),
        (1., 738., 839., 135., 274., &menu),
    ] {
        let project = |x: f32, y: f32| 252. + (y - 252.) * side * (x - 510.) / 382.;
        p.area(x0 - 4., y0 - 4., x1 + 8., y1 + 12., |x, y, b| {
            let world_y = 252. + (y - 252.) * 382. / (x - 510.).abs();
            let u = (x - x0) / (x1 - x0);
            let v = (world_y - y0) / (y1 - y0);
            if !(0. ..1.).contains(&u) || !(0. ..1.).contains(&v) {
                let shade = ease(x0 - 3., x0 + 6., x)
                    * ease(x1 + 7., x1 + 1., x)
                    * ease(y0, y0 + 10., world_y)
                    * ease(y1 + 12., y1, world_y);
                return mul(b, 1. - 0.48 * shade);
            }
            let z = side * (x - 510.) / 382.;
            let s0 = side * (x0 - 510.) / 382.;
            let s1 = side * (x1 - 510.) / 382.;
            let corrected = (1. / z - 1. / s0) / (1. / s1 - 1. / s0);
            let reflected = ease(0.24, 0.0, (u - 0.32 + 0.26 * v).abs());
            mix(
                mul(art.at(corrected * 1020., v * 600.), 0.84),
                c(0xeee0be),
                0.075 * reflected,
            )
        });
        p.line((x0, project(x0, y0)), (x1, project(x1, y0)), 2., 0x956949);
    }
}
fn wallpaper(run: f32, h: f32, left: bool) -> Color {
    let n = noise(run * 0.013, h * 0.018);
    let blot = noise(run * 0.078, h * 0.096);
    let fine = noise(run * 0.48, h * 0.34);
    let seam = run.rem_euclid(158.);
    let fx = (run + ((h / 32.).floor().rem_euclid(2.)) * 14.).rem_euclid(28.) - 14.;
    let fy = h.rem_euclid(32.) - 16.;
    let petals = ease(2.8, 0.7, ((fx.abs() - 3.7) * 1.3).hypot(fy.abs() - 4.1));
    let age = 0.32 * n
        + 0.21 * blot
        + 0.12 * fine
        + 0.26 * ease(266., 337., h)
        + 0.16 * ease(130., 70., h);
    let paper = grad(0xe4cfa0, 0x8f6840, age + 0.12 * petals);
    let joined = seam.min(158. - seam);
    let pasted = mul(paper, 1. - 0.045 * ease(2., 0., joined));
    // Only the last few centimetres of one join have come unpasted.
    // Its top and bottom stay held; at the dado the paper is still tucked in.
    let loose = ease(284., 313., h) * ease(330., 320., h);
    if !left || !(150. ..174.).contains(&run) || loose < 0.001 {
        return pasted;
    }
    let edge = run - 158.;
    let width = 4.2 * loose;
    let gap = ease(-0.5, 0.6, edge) * ease(width + 0.4, width - 0.6, edge);
    let backing = grad(0xb8a383, 0xc9bb97, 0.46 * fine + 0.35 * blot);
    let lip = ease(1.3, 0., (edge - width).abs()) * loose;
    let shadow = ease(2.8, 0.0, (edge - width + 1.5).abs()) * loose;
    mix(
        mul(mix(pasted, backing, gap), 1. - 0.17 * shadow),
        c(0xebd5ab),
        0.31 * lip,
    )
}
pub(super) fn shop(p: &mut Art) -> Sun {
    exterior(p);
    let mut depth = vec![0.; p.px.len()];
    let mut rear = Art::new(782, 460);
    rear.fade(0., 0., 1020., 600., 0x8d735e, 0xe7dcb1);
    rear.fade(0., 301., 1020., 300., 0x517f77, 0x152e2b);
    rear.rect(0., 301., 1020., 7., 0x522d1b);
    kitchen(&mut rear);
    // Grease gathers above the range. Tiles near the counter have been
    // wiped repeatedly, and the old grout is darker at the joints.
    rear.area(429., 115., 829., 324., |x, y, b| {
        let stove = ease(206., 20., (x - 721.).abs());
        let stain = 0.45 * noise(x * 0.012, y * 0.027)
            + 0.31 * noise(x * 0.09, y * 0.032)
            + 0.24 * noise(x * 0.18, y * 0.24);
        let dark = stove * (0.21 + 0.66 * ease(314., 133., y)) * stain;
        mix(mul(b, 1. - 0.44 * dark), c(0x754528), dark * 0.62)
    });
    // The worker stands on the far side of the range, with a hand on the
    // side handle. The pot, ledge, dishes and towel all occlude the figure.
    rear.poly(
        &[
            (611., 202.),
            (626., 193.),
            (638., 183.),
            (650., 187.),
            (651., 203.),
            (666., 212.),
            (669., 241.),
            (651., 278.),
            (653., 328.),
            (591., 328.),
            (597., 255.),
            (595., 227.),
        ],
        0x393932,
    );
    rear.egg(642., 173., 16., 22., -0.23, 0x453f35, 1.);
    rear.egg(636., 166., 16., 15., -0.31, 0x302f2c, 1.);
    rear.poly(
        &[
            (651., 165.),
            (657., 170.),
            (657., 175.),
            (662., 181.),
            (657., 183.),
            (655., 191.),
            (649., 193.),
            (642., 185.),
        ],
        0x494236,
    );
    rear.poly(
        &[
            (619., 207.),
            (630., 214.),
            (624., 251.),
            (638., 266.),
            (658., 264.),
            (663., 270.),
            (634., 278.),
            (608., 256.),
            (604., 239.),
        ],
        0x47453b,
    );
    rear.stroke((627., 210.), (622., 240.), 2.8, 0x746a53, 0.65);

    rear.area(200., 120., 826., 437., |x, y, b| {
        let scuff = noise(x * 0.067, y * 0.19);
        let shadow = ease(169., 120., y) * 0.21 + 0.09 * ease(362., 423., y);
        mul(b, 0.94 + 0.09 * scuff - shadow)
    });
    let mut i = 0;
    p.all(|x, y, b| {
        let k = ((x - 510.).abs() / 382.)
            .max((y - 252.) / 254.)
            .max((252. - y) / 185.);
        let here = i;
        i += 1;
        if k > 1. {
            if y > 519. {
                depth[here] = (254. / (y - 252.) - 1.) / 0.32
            }
            return b;
        }
        let scale = k.max(0.47);
        let z = (1. / scale - 1.) / 0.32;
        depth[here] = z;
        let u = 510. + (x - 510.) / scale;
        let v = 252. + (y - 252.) / scale;
        let wear = noise(u * 0.12 + z * 31., v * 0.25) * 0.06
            + noise(u * 0.034 + z * 7., v * 0.043) * 0.10
            + 0.048;
        if k <= 0.47 {
            return mul(
                rear.at(510. + (x - 510.) / 0.59, 252. + (y - 252.) / 0.59),
                0.834 + wear * 0.65,
            );
        }
        if v > 505. {
            let tile = ease(2.4, 0.4, ((u - 510. + 47.).rem_euclid(94.) - 47.).abs()).max(ease(
                0.022,
                0.003,
                ((z + 0.205).rem_euclid(0.41) - 0.205).abs(),
            ));
            let age = noise(u * 0.07, z * 12.) * 0.15 + noise(u * 0.17, z * 31.) * 0.09;
            let polish =
                ease(141., 21., (u - 510.).abs()) * (0.14 + 0.07 * noise(u * 0.023, z * 5.));
            return mul(
                grad(0x9a8b75, 0x544736, tile),
                0.57 + age + polish + wear * 0.5 - 0.065 * z,
            );
        }
        if v < 68. {
            return grad(
                0x554036,
                0xaa8667,
                if (z + 0.07).rem_euclid(0.65) < 0.07 {
                    0.04
                } else {
                    0.5
                },
            );
        }
        let run = z * 228. + if x > 510. { 142. } else { 0. };
        if x < 510. && (2.74..3.47).contains(&z) && v > 132. {
            let inset = (z - 2.74).min(3.47 - z);
            if inset < 0.045 || v < 141. {
                return c(0x645745);
            }
            if inset < 0.11 {
                return c(0x423e36);
            }
            return grad(
                0x333932,
                0x8a8876,
                0.18 + 0.27 * ease(141., 480., v) + 0.22 * ease(2.9, 3.44, z),
            );
        }
        let col = if v > 343. {
            let paint = grad(
                0x1e332d,
                0x36554c,
                if (z * 10.).fract() < 0.08 { 0.12 } else { 0.82 },
            );
            let abrasion =
                noise(run * 0.031, v * 0.121) * 0.66 + noise(run * 0.26, v * 0.25) * 0.34;
            let damage = ease(
                0.77,
                0.94,
                abrasion + 0.1 * ease(392., 345., v) + 0.09 * ease(460., 505., v),
            );
            mix(paint, c(0x93704c), damage * 0.77)
        } else if v > 331. {
            let chip = noise(run * 0.14, v * 0.45);
            grad(0x3e291c, 0xa5825c, 0.83 * ease(0.68, 0.94, chip))
        } else {
            wallpaper(run, v, x < 510.)
        };
        mul(col, 0.80 + wear * 0.54 - 0.20 * ease(260., 67., v))
    });
    wall_details(p);
    install_range(p, &mut depth);
    for (x, y) in [(510., 155.), (285., 120.), (738., 120.)] {
        let s = if y > 130. { 0.66 } else { 1. };
        p.line((x, y - 49. * s), (x, y), 2.6, 0x382921);
        p.poly(
            &[
                (x - 28. * s, y + 13. * s),
                (x - 10. * s, y - 5. * s),
                (x + 10. * s, y - 5. * s),
                (x + 28. * s, y + 13. * s),
            ],
            0x3f4339,
        );
        p.oval(x, y + 13. * s, 28. * s, 5. * s, 0xbfa478);
    }
    layer(p, &mut depth, 1.97, garnish);
    let mut aged = p.clone();
    let mut aged_depth = depth.clone();
    // Chair backs repeatedly brush the painted returns at this height.
    let mut idx = 0;
    aged.all(|x, y, col| {
        let z = depth[idx];
        idx += 1;
        let k = 1. + 0.32 * z;
        let u = (x - 510.) * k;
        let v = 252. + (y - 252.) * k;
        if (u.abs() - 382.).abs() > 1. || !(0.06..2.75).contains(&z) {
            return col;
        }
        let contact = ease(28., 3., (v - 367.).abs())
            * (ease(0.62, 0.10, (z - 0.45).abs()).max(ease(0.55, 0.13, (z - 1.92).abs())));
        let scuff = ease(0.28, 0.75, noise(z * 19. + u, v * 0.22));
        mix(col, c(0x937d62), 0.66 * scuff * contact)
    });
    furnishings(p, &mut depth, false);
    furnishings(&mut aged, &mut aged_depth, true);
    grain(p, 0.093);
    grain(&mut aged, 0.093);
    Sun::new(p, &depth, &aged)
}

fn furnishings(p: &mut Art, depth: &mut [f32], worn: bool) {
    for (s, z) in [(0.618, 1.93), (0.857, 0.52)] {
        for side in [-1., 1.] {
            let front = s > 0.8;
            let cx = 510. + side * if front { 221. } else { 218. };
            if (front && side < 0.) || (!front && side > 0.) {
                layer(p, depth, z + 0.36, |p| {
                    seat(
                        p,
                        |u, h, v| table_point(cx, s, -side * 147. + u, h, 0.48 + v / 175.),
                        s,
                        false,
                    )
                });
            }
            layer(p, depth, z, |p| dining(p, cx, s, front, worn));
            near_seats(p, depth, cx, s, front, worn);
        }
    }
}

#[cfg(test)]
mod range_tests {
    use super::*;
    #[test]
    fn front_of_range_extends_to_its_floor_contact() {
        let mut p = Art::new(510, 300);
        let mut depth = vec![3.6; p.px.len()];
        install_range(&mut p, &mut depth);
        let z = (1. / 0.59 - 1.) / 0.32;
        let floor = 252. + 254. * 0.59;
        let get = |x: f32, y: f32| depth[(y / p.unit) as usize * p.w + (x / p.unit) as usize];
        for y in [340., 360., 380., floor - 2.] {
            assert!((get(620., y) - z).abs() < 0.001);
        }
        assert_eq!(get(620., floor + 4.), 3.6);
    }
}
