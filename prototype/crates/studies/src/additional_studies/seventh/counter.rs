//! Daylight on a low tea counter. Everything here is painted in the same
//! space as the book, including the shelves behind the two sliding panes.
use super::{album::PAGE_TOP, ink::*};
const TOP: f32 = 206.;
const BASE: f32 = TOP + 390.; // 1.30 m to the marble lip
fn storefront(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0xdfe7e9, 0x80999d);
    // A broad sash window looks into out-of-focus plane trees and shop fronts.
    for j in 0..10 {
        let x = j as f32 * 96. - 49.;
        let y = 33. + hash(42, j) * 44.;
        p.rect(
            x,
            y,
            95.,
            202.,
            if j % 3 == 0 { 0xc3b7ab } else { 0xd6d1cd },
        );
        p.rect(x, y - 4., 95., 6., 0x9ea5a7);
        for i in 0..3 {
            p.rect(x + 10. + i as f32 * 30., y + 14., 16., 43., 0x8399a2);
        }
    }
    for i in 0..7 {
        let x = i as f32 * 139. + 38.;
        p.curve(
            (x, 347.),
            (x + 26., 90.),
            (x - 59., -44.),
            9. + rnd(i) * 19.,
            0x566967,
        );
    }
    for i in 0..740 {
        let x = hash(i, 86) * 1060.;
        let y = hash(i, 6) * 262. - 58.;
        if noise(x * 0.009, y * 0.014) < 0.31 {
            continue;
        }
        let col = [0x3e7468, 0x729970, 0x9cbb83, 0x6da794, 0xe3f0bf, 0xe9f8eb][i as usize % 6];
        p.egg(
            x,
            y,
            5. + rnd(i) * 28.,
            4. + hash(i, 4) * 18.,
            rnd(i) * 5.,
            col,
            0.54,
        );
    }
    p.glow(420., 94., 480., 256., 0xf4ffff, 0.58);
    for i in 0..130 {
        let r = 4. + rnd(i) * 12.;
        p.egg(
            hash(i, 18) * 931.,
            hash(i, 33) * 205.,
            r,
            r,
            0.,
            0xfafff7,
            0.14 + hash(i, 43) * 0.46,
        );
    }
    for x in [65., 308., 576., 826.] {
        p.rect(x - 4., 0., 26., 385., 0x465762);
        p.rect(x, 0., 15., 380., 0xe9e9df);
        p.rect(x + 9., 0., 3., 351., 0xa6b2b3);
    }
    p.fade(0., 127., 888., 12., 0xf9f9ee, 0x7f9193);
    p.fade(0., 255., 875., 20., 0xc3cacb, 0x677a7f);
    p.fade(0., 275., 905., 187., 0xadc2c0, 0x7a9194);
    // Close right return wall with a run of shelves deeper inside the shop.
    p.fade(850., 0., 171., 497., 0x738a89, 0x485457);
    for i in 0..4 {
        let y = 62. + i as f32 * 112.;
        p.rect(884., y - 93., 137., 95., 0x39464a);
        for j in 0..4 {
            let x = 893. + j as f32 * 37.;
            let h = 74. + 6. * (i % 2) as f32;
            p.fade(
                x,
                y - h,
                33.,
                h,
                [0x31645c, 0x913e35, 0xdbccc0, 0x536772][i as usize % 4],
                0x293f47,
            );
            p.rect(x + 8., y - h + 15., 17., 34., 0xdcd3c0);
        }
        p.fade(867., y, 153., 14., 0x97766a, 0x4c3a3b);
    }
    p.fade(0., 457., 1020., 143., 0xafaca7, 0xd7d8d1);
    for i in -6..=6 {
        let x = i as f32 * 114.;
        p.line((510. + x, 457.), (510. + x * 1.35, 601.), 2., 0x878d90);
    }
    p.line((0., 523.), (1020., 523.), 1.8, 0x9b9e9d);
    let far = p.clone();
    p.all(|x, y, _| {
        let mut b = far.at(x, y);
        for j in 1..13 {
            let (u, v) = rot(x, y, (j as f32).sqrt() * 1.7, j as f32 * 2.4);
            b = mix(b, far.at(u, v), 1. / (1. + j as f32));
        }
        mix(b, c(0xf4fafc), 0.17 + 0.19 * ease(640., 96., x))
    });
    p.glow(378., 37., 453., 282., 0xffffff, 0.31);
    p.glow(517., 586., 537., 105., 0x172327, 0.87);
    p.egg(517., 582., 446., 24., 0., 0x1b2628, 0.65);
}

fn caddy(p: &mut Art, x: f32, y: f32, w: f32, h: f32, col: u32, seed: i32) {
    let top = y - h;
    let yaw = (rnd(seed) - 0.5) * 0.23;
    let label = 0xe9e6d8;
    p.egg(x + 6., y + 1., w * 0.69, 6., 0., 0x142126, 0.78);
    p.area(x - w * 0.5, top - 5., x + w * 0.5, y + 5., |u, v, b| {
        let dx = (u - x) * 2. / w;
        let z = (1. - dx * dx).max(0.).sqrt();
        let k = (v - top - 4.1 * z) / h;
        if !(0. ..=1.).contains(&k) {
            return b;
        }
        let l = (dx.asin() + yaw).abs();
        let rim = k.min(1. - k);
        let mut paint = c(col);
        if k < 0.105 || rim < 0.026 {
            paint = grad(0x69767a, 0xe0d4c6, ease(0.007, 0.03, rim));
            if k > 0.085 && k < 0.105 {
                paint = c(0x344044);
            }
        } else if l < 0.46 && (0.28..0.79).contains(&k) {
            paint = c(label);
        }
        let base = mul(
            paint,
            0.37 + 0.56 * z - 0.23 * dx + 0.15 * ease(0.08, 0., (dx - 0.77).abs()),
        );
        let sheen = 0.14 * ease(0.4, 0.01, (dx + 0.58).abs());
        mix(base, c(0xd9efff), sheen * if rim < 0.08 { 2.1 } else { 1. })
    });
    let cx = x - yaw.sin() * w * 0.5;
    let cy = top + h * 0.5;
    p.egg(cx - 3., cy - 1., 5., 2.3, 0.65, 0x45736a, 1.);
    p.egg(cx + 3., cy - 3., 5., 2.6, -0.83, 0x2d594d, 1.);
    p.stroke((cx - 6., cy + 10.), (cx + 6., cy + 10.), 2., 0x7d6554, 0.7);
    p.egg(x, top, w * 0.5, 4.35, 0., 0xc8ceca, 1.);
    p.egg(x, top, w * 0.45, 3., 0., 0x69777c, 1.);
    p.egg(x - w * 0.12, top - 1., w * 0.27, 1.1, 0., 0xe9f4f4, 0.63);
}

fn jar(p: &mut Art, x: f32, y: f32, w: f32, h: f32, seed: i32) {
    let top = y - h;
    let base = y - 7.;
    p.egg(x + 7., y, w * 0.67, 8., 0., 0x142229, 0.54);
    p.boxa(x - w * 0.48, top + 18., w * 0.96, h - 20., 0x23505b, 0.44);
    let palette = if seed < 3 {
        [0x9b2e49, 0xc05260, 0xe68c80, 0xa43754]
    } else {
        [0xbc5620, 0xec992f, 0xe07424, 0xf5ae53]
    };
    // Pack the layers upwards from the glass base, with only the top row uneven.
    let rows = 5 + (seed % 2);
    for layer in 0..rows {
        for slot in 0..7 {
            let q = seed * 61 + layer * 7 + slot;
            let u = x + (slot as f32 - 3.) * w * 0.125 + (rnd(q) - 0.5) * 3.;
            let v = base
                - 4.8
                - layer as f32 * 8.6
                - (hash(q, 7) - 0.5) * if layer == rows - 1 { 7. } else { 2. };
            let angle = (hash(q, 9) - 0.5) * 1.6;
            p.egg(u, v, 7.8, 5.7, angle, 0x542a29, 0.86);
            p.egg(
                u,
                v - 0.8,
                7.2,
                5.2,
                angle,
                palette[(hash(q, 61) * 3.99) as usize],
                1.,
            );
        }
    }
    // Bulged shoulders, curved label, vertical reflections of the front window.
    p.area(x - w * 0.5, top + 4., x + w * 0.5, y + 4., |u, v, b| {
        let dx = (u - x) * 2. / w;
        let span = 0.97 - 0.22 * ease(22., 6., v - top) - 0.06 * ease(y - 6., y + 4., v);
        if dx.abs() > span {
            return b;
        }
        let z = (1. - dx * dx).sqrt();
        let k = (v - top - 4. * z) / h;
        let mut under = b;
        if dx.abs() < 0.49 && (0.44..0.66).contains(&k) {
            under = c(0xf6f1e2);
            if dx * dx + ((k - 0.55) * 2.1).powi(2) < 0.022 {
                under = c(palette[0]);
            }
        }
        let edge = dx.abs() / span;
        let rim = ease(0.77, 1., edge);
        let base = mul(
            under,
            0.2 + 0.82 * z - 0.14 * dx - 0.2 * ease(0.88, 0.96, k),
        );
        let strip = |q: f32, width: f32| ease(width, width * 0.44, (dx - q).abs());
        let skylight = (0.45 * strip(-0.67, 0.115) + 0.18 * strip(0.81, 0.08))
            * (0.45 + 0.53 * ease(0.91, 0.28, k));
        let g = 0.48 * rim
            + skylight
            + 0.22 * ease(0.7, 0.14, k) * strip(-0.3, 0.51)
            + 0.33 * ease(0.065, 0.015, (k - 0.94).abs());
        mix(base, c(0xe4f6ff), g)
    });
    let metal = 0xb3ada1;
    p.fade(x - w * 0.39, top - 5., w * 0.78, 14., metal, 0x392e30);
    p.egg(x, top - 5., w * 0.39, 4., 0., 0xb9c3c0, 1.);
    p.egg(x - w * 0.16, top - 4., w * 0.18, 1.5, 0., 0xf1ffff, 0.93);
}

fn frame(p: &mut Art, x: f32, y: f32, w: f32, h: f32) {
    p.area(x, y, x + w, y + h, |u, v, _| {
        let trim = (v - y).min(y + h - v);
        let variation = noise(u * 0.019, v * 0.62 + 0.39 * (u * 0.03).sin());
        let col = grad(0x638d87, 0x22484a, (v - y) / h);
        let col = mix(col, c(0xbdccbe), 0.46 * ease(3., 0.3, trim));
        mul(
            col,
            0.86 + 0.22 * variation - 0.28 * ease(1.7, 0.1, (trim - 4.9).abs()),
        )
    });
}

fn shelves(p: &mut Art) {
    for x in [107., 851.] {
        p.fade(x, 545., 62., BASE - 545., 0x16292e, 0x3c6565);
        p.rect(x, BASE - 4., 62., 4., 0x172429);
    }
    p.rect(94., 222., 832., 339., 0x2d4647);
    for (row, y) in [388., 545.].into_iter().enumerate() {
        let h = if row == 0 { 157. } else { 139. };
        p.fade(114., y - h, 792., h, 0x162632, 0x776a5d);
        // Recessed back and visible shelf depth seen from above.
        p.poly(
            &[(114., y), (151., y - 33.), (872., y - 33.), (906., y)],
            0x89766b,
        );
        // One unobstructed row per shelf. The mullion separates varieties
        // and every container rests on the same board as its neighbours.
        if row == 0 {
            for (bay, origin) in [175., 575.].into_iter().enumerate() {
                let col = if bay == 0 { 0x397869 } else { 0x80404b };
                for i in 0..4 {
                    caddy(
                        p,
                        origin + i as f32 * 90.,
                        y - 13.,
                        73.,
                        105.,
                        col,
                        i + bay as i32 * 4,
                    );
                }
            }
        } else {
            for (bay, origin) in [190., 590.].into_iter().enumerate() {
                for i in 0..3 {
                    jar(
                        p,
                        origin + i as f32 * 120.,
                        y - 13.,
                        94.,
                        100.,
                        i + bay as i32 * 3,
                    );
                }
            }
        }
        p.area(113., y - h, 908., y, |x, v, b| {
            let side = ease(0., 47., (x - 113.).min(908. - x));
            let sun = ease(0., 63., v - y + h);
            mul(
                b,
                (0.41 + 0.6 * side * sun) * (1. - 0.52 * ease(y - 11., y, v)),
            )
        });
        frame(p, 100., y, 820., if row == 0 { 16. } else { 28. });
    }
    // A single, broad reflection keeps the recessed shelves quiet.
    p.area(113., 228., 907., 555., |x, y, b| {
        let light = ease(214., 15., (x + y * 0.27 - 339.).abs());
        mix(b, c(0xd0edf5), 0.04 + 0.09 * light)
    });
    for (x, w) in [(91., 24.), (905., 24.), (505., 10.)] {
        p.rect(x, 224., w, 338., 0x214348);
        p.rect(x + 1., 224., w * 0.72, 338., 0x436d68);
        p.rect(x + 1., 224., 2., 338., 0xabc0b3);
        p.rect(x + w - 4., 224., 2., 338., 0x132d34);
    }
    frame(p, 86., 555., 848., 23.);
    frame(p, 84., 218., 852., 16.);
    // The stone worktop projects in front of the glass.
    p.area(68., 164., 952., TOP + 14., |x, y, b| {
        if (x - 510.).abs() > 389. + (y.min(TOP) - 164.) * 1.26 {
            return b;
        }
        let vein = noise(x * 0.014, y * 0.048 + 0.4 * (x * 0.011).cos());
        let stone = grad(
            0xb1baba,
            0xf5f4ed,
            0.53 + 0.38 * vein - 0.31 * ease(0.09, 0.01, (vein - 0.45).abs()),
        );
        let light = if y < TOP {
            1.
        } else if y < TOP + 2. {
            1.12
        } else {
            0.68 + 0.12 * ease(TOP + 14., TOP, y)
        };
        mul(stone, light * (0.97 + 0.05 * hash(x as i32, y as i32)))
    });
}
fn sprig(p: &mut Art) {
    let x = 804.;
    p.glow(x + 37., 185., 109., 10., 0x263336, 0.65);
    // A few long stems in a translucent apothecary bottle.
    for i in 0..7 {
        let stem = (x + 5. * (i as f32).sin(), 147.);
        let u = x + (rnd(i + 59) - 0.55) * 181.;
        let v = hash(i, 33) * 79. - 23.;
        let mid = (lerp(x, u, 0.36), lerp(104., v, 0.42));
        p.curve(stem, mid, (u, v), 2., 0x415340);
        for j in 0..9 {
            let t = 0.29 + 0.087 * j as f32;
            let s = 1. - t;
            let a = stem.0 * s * s + 2. * mid.0 * t * s + u * t * t;
            let b = stem.1 * s * s + 2. * mid.1 * t * s + v * t * t;
            let angle = -1.52 + if (j + i) % 2 == 0 { 0.93 } else { -0.93 } + 0.32 * hash(i, j);
            let len = 5. + hash(j, i) * 9.;
            let (dx, dy) = rot(a, b, len, angle);
            p.egg(
                dx,
                dy,
                len + 1.,
                len * 0.42,
                angle,
                [0x456750, 0x67965b, 0x245345, 0x96a570][j as usize % 4],
                0.95,
            );
            p.stroke((a, b), (dx, dy), 0.9, 0xc0c895, 0.68);
        }
    }
    p.egg(x, 182., 37., 6., 0., 0x163138, 0.63);
    p.area(x - 37., 97., x + 37., 186., |u, v, b| {
        let w = 16. + 19. * ease(113., 132., v) - 4. * ease(172., 186., v);
        let a = (u - x) / w;
        if a.abs() > 1. {
            return b;
        }
        let col = mix(
            b,
            grad(0x1e665f, 0x133b3c, 0.5 + 0.48 * a),
            if v > 137. { 0.89 } else { 0.68 },
        );
        let strip = 0.69 * ease(0.08, 0., (a + 0.74).abs())
            + 0.42 * ease(0.15, 0., (a + 0.5).abs())
            + 0.39 * ease(0.07, 0., (a - 0.87).abs());
        mix(
            col,
            c(0xdefff8),
            strip + 0.36 * ease(3., 0.2, (v - 138.).abs()) + 0.31 * ease(5., 1., (v - 181.).abs()),
        )
    });
    p.egg(x, 98., 18., 3., 0., 0x1e4e53, 0.92);
    p.egg(x, 98., 15., 1.4, 0., 0xe9ffff, 0.71);
}

pub(super) fn paint(p: &mut Art) {
    storefront(p);
    shelves(p);
    // A single cup leaves the reading surface clear.
    p.glow(232., 185., 79., 11., 0x414849, 0.68);
    p.egg(215., 183., 55., 8., 0., 0x889b97, 1.);
    p.egg(215., 180., 55., 7., 0., 0xe9ede4, 1.);
    p.egg(215., 177., 22., 4., 0., 0x415558, 0.84);
    p.area(178., 137., 252., 179., |x, y, b| {
        let k = (y - 137.) / 42.;
        let u = (x - 215.) / (35. - 17. * k * k);
        if u.abs() > 1. {
            return b;
        }
        mul(c(0xc3dcd4), 0.92 - 0.18 * u - 0.28 * u * u - 0.18 * k)
    });
    p.egg(215., 137., 35., 6., 0., 0xf6f7ed, 1.);
    p.egg(215., 137., 32., 4.7, 0., 0x6a7262, 1.);
    p.egg(215., 138., 30., 3., 0., 0x977347, 1.);
    sprig(p);
    folio(p);
    p.all(|x, y, b| {
        let sun = ease(220., 12., (x + y * 0.52 - 453.).abs()) * ease(600., 165., y);
        let grain = hash(x as i32, y as i32) - 0.5;
        let light = 1.04 + 0.032 * grain - 0.13 * ease(358., 530., (x - 503.).abs());
        let surface = mul(b, light);
        mix(surface, c(0xf4fbff), sun * 0.09)
    });
}
fn folio(p: &mut Art) {
    // The ledge of the sloping book rest touches the worktop just behind the bullnose.
    let width = 1020. * super::album::PAGE_SCALE;
    let foot = PAGE_TOP + 600. * super::album::PAGE_SCALE;
    p.egg(516., foot, width + 27., 8., 0., 0x422421, 0.73);
    p.fade(
        510. - width - 14.,
        foot + 6.,
        2. * (width + 14.),
        3.5,
        0x936655,
        0x3e3030,
    );
}
