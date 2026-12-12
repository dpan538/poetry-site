//! Looking straight out of a moving window. The hills, platform, family
//! and near rail sweep past at their respective depths.
use super::figure::*;
use super::*;
const HORIZON: f32 = 155.;
const FEET: f32 = 392.;
const FLOOR: f32 = 302.;
const PAVING_JOINTS: [f32; 4] = [318., 343., 379., 428.];
fn slide(x: f32, y: f32, travel: f32) -> f32 {
    x - travel * (y - HORIZON) / (FEET - HORIZON)
}

pub(super) fn valley(p: &mut Art) {
    p.area(0., 0., 1020., 302., |x, y, _| {
        let drift = (y + 17. * noise(x * 0.003, y * 0.014) - 0.051 * x) * 0.057;
        let grain = noise(x * 0.006, drift) * 0.5
            + noise(x * 0.018, drift * 2.) * 0.33
            + noise(x * 0.057, drift * 4.) * 0.17;
        let west = ease(0., 813., x);
        let sky = grad(0x507684, 0xffd697, ease(-54., 171., y));
        let haze = grad(0xd38c60, 0xffedb5, ease(5., 142., y));
        let cloud = mix(sky, haze, 0.48 * ease(0.32, 0.68, grain) + 0.31 * west);
        mix(cloud, c(0xffdf99), west * ease(0.14, 0.66, grain) * 0.44)
    });
    for i in 0..4 {
        let col = [0xc69772, 0x966d5c, 0x6a6561, 0x495252][i as usize];
        for x in 0..510 {
            let u = x as f32 * 2.;
            let layer = i as f32;
            let sample = |k: f32| noise(k * u + 37. * layer, 42. + layer);
            let y = 124. + 36. * layer
                - 57. * sample(0.0031)
                - 24. * sample(0.013)
                - 7. * sample(0.061)
                + 18. * (0.019 * u + layer * 0.68).sin()
                + 26. * ease(520., 838., u);
            p.boxa(u, y, 2.4, 305. - y, col, 0.92);
            p.boxa(u, y, 2.4, 2. + 4. * sample(0.214), 0xd89864, 0.25);
        }
    }
    p.glow(754., 133., 404., 178., 0xffc078, 0.45);
    p.glow(759., 99., 138., 123., 0xffc071, 0.58);
    p.oval(759., 96., 25., 24.6, 0xffefb8);
    p.glow(759., 96., 87., 79., 0xfff0a9, 0.76);
    p.glow(759., 95., 325., 22., 0xffdf98, 0.35);
    // Faint houses on the far bank above a ribbon of river.
    for i in 0..29 {
        let x = 815. * rnd(i + 26) + 132.;
        let y = 199. + 22. * rnd(i + 121);
        let w = 10. + 13. * rnd(i + 81);
        p.boxa(x, y, w, 12., 0xf5bd7d, 0.48);
        p.veil(
            &[
                (x - 1., y),
                (x + 3., y - 6.),
                (x + w - 3., y - 6.),
                (x + w + 2., y),
            ],
            0x503f39,
            0.81,
        );
        p.rect(x + 2., y + 3., w * 0.15, 6., 0x664842);
    }
    p.fade(0., 232., 1020., 57., 0xb18a70, 0x395252);
    for j in 0..134 {
        let x = 1020. * rnd(j + 74);
        p.boxa(
            x,
            235. + rnd(j + 181) * 14.,
            4. + 36. * rnd(j + 1),
            1.2,
            0xffda97,
            rnd(j + 18) * 0.9,
        )
    }
    for j in 0..36 {
        let x = j as f32 * 31. - 21.;
        let high = 25. + 76. * rnd(j + 313);
        p.line((x, 318.), (x + 3., 311. - high), 5.4, 0x40382d);
        spray(
            p,
            x,
            290. - high * 0.58,
            high * 0.54,
            j + 612,
            [0x27342d, 0x3e4b32, 0x6b723b, 0xb59545, 0xf5bd6b],
        )
    }
    soften(p, 1.77);
    // The part of the landscape plate underneath the platform is unused.
    // Keep an independent, backlit tree layer there, so all of its leaves
    // hold their shape and direction of light as they cross the window.
    p.area(0., 307., 1020., 598., |x, y, _| {
        let v = y - 307.;
        let u = x + TREES;
        let clusters = noise(u * 0.021, v * 0.038);
        let leaves = noise(u * 0.084, v * 0.146);
        let tips = noise(u * 0.32, v * 0.48);
        let mut depth: f32 = -2.;
        let local = (u - 1227.) / 143.;
        let center = local.round() as i32;
        for j in (center - 2).max(0)..=(center + 2).min(6) {
            let h = crown_top(j);
            for k in 0..3 {
                let (dx, dy) = branch(k);
                let r = 76. + 38. * rnd(44 * j + k as i32);
                let a = (u - 1227. - 143. * j as f32 - dx) / r;
                let b = (v - h - dy) / (r * 0.72);
                depth = depth.max(1. - a * a - b * b);
            }
        }
        let fringe = (clusters - 0.5) * 0.84 + (leaves - 0.5) * 0.72 + (tips - 0.5) * 0.63;
        let cover = ease(-0.15, 0.12, depth + fringe) * ease(1023., 1089., u);
        let light =
            0.63 * (1. - depth.clamp(0., 1.)) + 0.35 * clusters + 0.47 * leaves + 0.37 * tips
                - 0.351;
        let glint = ease(0.52, 0.96, light) * ease(0.42, 0.89, tips);
        [cover, light.clamp(0., 1.), glint]
    });
}

const TREES: f32 = 989.;
fn crown_top(i: i32) -> f32 {
    93. - 88. * rnd(71 + i)
}
fn branch(i: usize) -> Pt {
    [(-91., 64.), (77., 79.), (-29., 0.)][i]
}

fn depot(p: &mut Art, x: f32) {
    let f = Frame::new((x, FLOOR), 1., 0.);
    // The shallow hipped roof of the projecting station bay is seen above
    // the long eaves. Its pilasters, sills and cornice share the same offset.
    p.fade(x - 620., 126., 620., 176., 0x957962, 0xffe6bc);
    p.rect(x - 622., 251., 623., 51., 0x743c2e);
    p.rect(x - 619., 251., 620., 6., 0x613628);
    p.area(x - 620., 137., x, 299., |u, v, col| {
        let row = (v / 5.6).floor();
        let tile = ((u - x) / 14.6 + 0.5 * row).floor();
        mul(
            col,
            0.91 + 0.108 * hash(tile as i32, row as i32)
                + 0.063 * ease(0.24, 0.02, (v / 5.6).fract()),
        )
    });
    for j in 0..5 {
        let a = x - 121. * j as f32 - 85.;
        p.rect(a - 7., 163., 65., 91., 0x56352f);
        p.rect(a - 3., 167., 57., 85., 0xd5b18a);
        p.fade(a, 170., 51., 78., 0x192331, 0x40525b);
        p.veil(
            &[(a, 188.), (a + 50., 170.), (a + 50., 198.), (a, 224.)],
            0x71949b,
            0.39,
        );
        for u in [15., 33.] {
            p.rect(a + u, 169., 2.71, 80., 0xaf8b67)
        }
        for y in [187., 207., 227.] {
            p.rect(a, y, 52., 2.7, 0xb4926c)
        }
        p.rect(a - 9., 250., 69., 5., 0xeee0bf);
        p.rect(a - 9., 255., 69., 3., 0x432725);
    }
    for dx in [-402., -292., -161., -4.] {
        p.rect(x + dx - 10., 143., 14., 112., 0xc3a17e);
        p.rect(x + dx - 12., 251., 18., 49., 0x4d3025);
        p.rect(x + dx - 8., 151., 4., 100., 0xffe0b5);
        p.rect(x + dx - 10., 251., 3., 49., 0x894435)
    }
    p.rect(x - 280., 156., 99., 146., 0x563124);
    p.rect(x - 271., 161., 81., 140., 0x2c2327);
    p.rect(x - 265., 167., 69., 71., 0x45535b);
    p.rect(x - 234., 160., 6., 142., 0x472422);
    for v in [192., 215.] {
        p.rect(x - 265., v, 70., 4., 0x47312a)
    }
    for dx in [-241., -225.] {
        p.rect(x + dx, 242., 3., 17., 0xe9a75e)
    }
    f.poly(
        p,
        &[(-637., -160.), (-513., -223.), (-82., -223.), (28., -160.)],
        0x693331,
    );
    for j in 0..34 {
        let q = -608. + j as f32 * 18.6;
        f.line(
            p,
            (q, -161.),
            (q * 0.646 - 107., -222.),
            1.8,
            0xb68668,
            0.46,
        );
    }
    // The shallow bay sits behind the projecting apron of the canopy.
    let tower = x - 202.;
    p.rect(tower, 52., 129., 57., 0xe9c9a1);
    p.rect(tower + 108., 52., 21., 57., 0x9c6a4d);
    p.rect(tower - 4., 56., 137., 6., 0x81503b);
    for dx in [9., 45., 81.] {
        p.rect(tower + dx - 3., 65., 29., 41., 0x57332b);
        p.rect(tower + dx, 67., 23., 37., 0x172734);
        p.boxa(tower + dx, 87., 23., 17., 0x7d7e74, 0.46);
        p.rect(tower + dx + 10., 67., 2.7, 37., 0xd8af84);
        p.rect(tower + dx, 84., 24., 2.6, 0xd8b18a);
        p.rect(tower + dx - 3., 103., 30., 2.8, 0x513534)
    }
    f.poly(
        p,
        &[(-213., -247.), (-144., -266.), (-63., -247.)],
        0x502425,
    );
    p.rect(tower - 12., 54., 152., 5., 0x2d1f25);
    f.line(p, (-212., -248.), (-144., -266.), 1.81, 0xd78d5a, 0.92);
    f.line(p, (-144., -266.), (-64., -248.), 2., 0xf4bf86, 0.87);
    for j in 0..5 {
        let x = x - 32. - j as f32 * 135.;
        p.line((x, 149.), (x, 219.), 9., 0x472d28);
        p.line((x, 203.), (x + 45., 151.), 6., 0x543228);
        p.line((x, 188.), (x - 32., 151.), 6., 0x673a2d)
    }
    p.veil(
        &[
            (x - 610., 147.),
            (x, 147.),
            (x, 161.),
            (x - 38., 184.),
            (x - 605., 184.),
        ],
        0x282133,
        0.56,
    );
    f.poly(
        p,
        &[
            (-632., -145.),
            (33., -145.),
            (64., -159.),
            (16., -197.),
            (-560., -197.),
        ],
        0x69382e,
    );
    f.poly(
        p,
        &[(-631., -146.), (64., -146.), (19., -137.), (-631., -137.)],
        0x291e24,
    );
    f.line(p, (-628., -160.), (63., -160.), 8., 0x994935, 1.);
    f.line(p, (-628., -164.), (63., -164.), 2.2, 0xffad6a, 0.89);
    f.line(p, (-629., -150.), (64., -150.), 9., 0x402723, 1.);
    f.line(p, (-621., -155.), (64., -155.), 2.6, 0xffcb88, 0.86);
    p.rect(x - 618., 298., 621., 4., 0x3e2e29);
    // Stains follow the eaves and brick courses, not the camera.
    p.area(x - 616., 41., x, 302., |u, y, col| {
        let a = u - x;
        if y < 106. {
            let in_tower = (-202. ..-73.).contains(&a) && y >= 53.;
            let in_roof = y >= 79. && a >= -513. - 1.93 * (y - 79.) && a < -82. + 1.72 * (y - 79.);
            if !in_tower && !in_roof {
                return col;
            }
        }
        if y < 145. && a > 16. + 1.15 * (y - 105.) {
            return col;
        }
        let grain = noise(0.22 * a, y * 0.93) * 0.14 + noise(0.88 * a, y * 0.11) * 0.064;
        let leak = noise(0.049 * a, 0.004 * y);
        let damp = (0.24 * ease(243., 299., y) + 0.18 * ease(197., 157., y)) * (0.2 + leak);
        let shade =
            ease(146., 181., y) * ease(326., 222., y) * ease(-12., -100., a + 0.36 * (y - 159.));
        let seam = if y > 107. && y < 141. {
            0.18 * ease(0.14, 0., ((a + 0.5 * y) / 14.).rem_euclid(1.))
        } else {
            0.
        };
        let stain = mul(col, 0.871 + grain + 0.117 * leak - damp - seam);
        mix(stain, c(0x171b23), 0.42 * shade)
    });
    // Oxidised rain gutter, pipe brackets, and the deep return at the
    // corner. A narrow band of eroded mortar catches the side light.
    p.fade(x - 20., 165., 9., 136., 0x3f3331, 0x74503a);
    p.boxa(x - 14., 165., 2.2, 136., 0xc49b70, 0.82);
    for y in [187., 243., 288.] {
        p.rect(x - 22., y, 12., 3., 0x453031)
    }
    p.stroke((x - 16., 294.), (x - 8., 301.), 6., 0x3c2b2b, 0.97);
    p.area(x - 620., 256., x - 20., 298., |u, v, col| {
        let row = (v / 6.7).floor();
        let tile = ((u - x) + row * 8.2).rem_euclid(16.4);
        let lime = 0.33 * ease(1.4, 0.05, tile) + 0.43 * ease(1.14, 0., v.rem_euclid(6.7));
        mix(col, c(0xb7a090), lime * noise((u - x) * 0.064, v * 0.061))
    });
    // The glass in the waiting-room doors catches a thin strip of the
    // opposite hillside. Keep the kick plates free of the brick texture.
    for a in [x - 267., x - 229.] {
        p.rect(a, 239., 34., 60., 0x482d26);
        p.rect(a + 3., 262., 28., 26., 0x6a4830);
        p.rect(a + 5., 263., 25., 23., 0x352325);
        p.rect(a + 1., 291., 32., 5., 0x785339);
        p.boxa(a + 2., 291., 31., 1.4, 0xcb9859, 0.62);
        p.veil(
            &[
                (a + 2., 186.),
                (a + 32., 177.),
                (a + 32., 188.),
                (a + 2., 192.),
            ],
            0xabb7ad,
            0.3,
        );
        p.boxa(a + 2., 196., 30., 17., 0xc99157, 0.18);
        p.boxa(a + 3., 202., 27., 1.2, 0xd5ad78, 0.47);
        let handle = if a < x - 240. { a + 27. } else { a + 4. };
        p.rect(handle, 242., 3., 15., 0xca9457);
        p.rect(handle, 242., 1.3, 14., 0xf8d18c);
    }
    p.rect(x - 282., 299., 104., 3., 0x92755c);
    p.veil(
        &[
            (x - 282., 302.),
            (x - 178., 302.),
            (x - 183., 306.),
            (x - 293., 306.),
        ],
        0x281e21,
        0.72,
    );
    let front = x - 319.;
    p.rect(front - 2., 177., 41., 52., 0x42353a);
    p.rect(front, 180., 36., 46., 0x927c61);
    for (a, y, w, h) in [
        (2., 186., 19., 24.),
        (22., 181., 12., 32.),
        (5., 211., 26., 12.),
    ] {
        p.rect(front + a, y, w, h, 0xc0ad8e);
        for k in 0..3 {
            p.rect(
                front + a + 2.,
                y + 3. + k as f32 * 3.54,
                w - 5.,
                1.,
                0x756451,
            )
        }
    }
    // The shaded bench sits against the wall, clear of the doorway.
    for dx in [-562., -444.] {
        let u = x + dx;
        p.egg(u + 36., 313., 72., 6.74, -0.023, 0x170f19, 0.61);
        p.glow(u + 51., 310., 79., 12., 0x1c151d, 0.56);
        p.veil(
            &[
                (u, 279.),
                (u + 103., 279.),
                (u + 111., 291.),
                (u - 5., 291.),
            ],
            0x4d3023,
            0.97,
        );
        for a in [u + 6., u + 95.] {
            p.line((a, 262.), (a + 5., 314.), 4.6, 0x1d1b1b);
            p.line((a - 1., 287.), (a - 4., 309.), 4., 0x231e21);
            p.line((a - 4., 275.), (a + 5., 279.), 3.8, 0x3d2922)
        }
        for y in [263., 270., 277., 286., 291.] {
            p.rect(u, y, 103., 5.8, 0x693e2a);
            p.rect(u, y, 103., 1.43, 0xc5834b);
            p.rect(u + 101., y, 3., 5.8, 0xc68551);
            for k in [6., 94.] {
                p.oval(u + k, y + 3., 1.24, 1.31, 0x321f1d)
            }
        }
    }
}

// A wayside sign by the end window, leaving a clear line out of the
// double doors. Its feet stand in the shade just beyond the benches.
fn nameboard(p: &mut Art, travel: f32) {
    let x = slide(373., 324., travel);
    if x < -85. {
        return;
    }
    for a in [x - 68., x + 68.] {
        p.egg(a, 324., 10., 2.8, 0., 0x201e24, 0.53);
        p.rect(a - 2.5, 194., 5., 129., 0x22313c);
        p.rect(a + 1., 195., 1.35, 127., 0x978c7a);
        p.rect(a - 5., 320., 10., 4., 0x2e3332);
    }
    p.rect(x - 81., 181., 162., 47., 0x111f34);
    p.fade(x - 79., 183., 158., 42., 0x365364, 0x1d3448);
    p.rect(x - 79., 183., 158., 1.5, 0xbca988);
    p.text(x - 69., 189., "AMTRAK", 1.21, 0xb6c1be);
    p.text(x - 69., 201., "LEWISTOWN", 3.42, 0xfff8e2);
    p.rect(x + 60., 190., 11., 2., 0xf6f0dc);
    p.rect(x + 60., 194., 11., 2., 0xe66b4b);
    p.rect(x + 78., 182., 2., 45., 0xb18a5e);
}
fn platform(p: &mut Art, base: &Art, travel: f32) {
    p.fade(0., FLOOR, 1020., 168., 0x98735b, 0xe5bc86);
    let joint = |u: f32, y: f32| (510. + (u - travel) * (y - HORIZON) / (FEET - HORIZON), y);
    for i in -5..19 {
        let u = i as f32 * 154.;
        p.stroke(joint(u, FLOOR), joint(u, 456.), 1.61, 0x77594b, 0.69);
        p.stroke(
            joint(u + 2., FLOOR),
            joint(u + 2., 456.),
            1.31,
            0xfff3cf,
            0.68,
        );
    }
    for y in PAVING_JOINTS {
        p.boxa(0., y, 1020., 1.66, 0x6f4a38, 0.63);
        p.boxa(0., y + 1.6, 1020., 1.3, 0xfff1cc, 0.75)
    }
    p.area(0., FLOOR, 1020., 457., |x, y, b| {
        let u = (x - 510.) * (FEET - HORIZON) / (y - HORIZON) + travel;
        let scattered = ease(457., 1103., u);
        let mottled = noise(u * 0.016, y * 0.041) + 0.36 * noise(u * 0.067, y * 0.19);
        let shade = ease(0.67, 0.27, mottled) * scattered * 0.46
            + ease(363., 353., y) * ease(-27., -35., u + 0.83 * (y - 302.)) * 0.81;
        // Surface wear and the swept strip along the wall are locked
        // to the same vanishing point as the joints.
        let z = 443. * (y - FLOOR) / (y - HORIZON);
        let slab = hash(
            (u / 154.).floor() as i32,
            PAVING_JOINTS.iter().filter(|&&a| a < y).count() as i32,
        );
        let patch = noise(u * 0.021, z * 0.042);
        let grit = noise(u * 0.24, z * 0.59);
        let pebble = noise(u * 0.081, z * 0.21);
        let scuff = ease(0.47, 0.19, 0.48 * patch + 0.32 * pebble + 0.2 * grit);
        let joint = (u + 77.).rem_euclid(154.) - 77.;
        let damp = ease(10., 0., joint.abs()) * (1. - patch) + ease(329., 300., y) * pebble;
        let texture = 0.799 + patch * 0.13 + 0.103 * slab + 0.136 * grit + 0.081 * pebble
            - 0.211 * scuff
            - 0.157 * damp;
        let gritstone = mul(b, texture * (0.891 + 0.173 * noise(u * 0.005, z * 0.02)));
        mix(gritstone, c(0x41323a), shade)
    });
    // Expansion joints and small chips remain fixed in platform space.
    for i in 0..24 {
        let u = rnd(i + 824) * 2450. - 370.;
        let y = 315. + rnd(i + 217) * 107.;
        let mut a = joint(u, y);
        for j in 1..8 {
            let b = joint(
                u + 6.84 * j as f32 + 2. * rnd(i * 17 + j),
                y + 9. * rnd(j + i * 31),
            );
            p.stroke(a, b, 1.14, 0x62422c, 0.38 * rnd(j + i));
            a = b
        }
    }
    p.rect(0., 435., 1020., 22., 0xd8a24d);
    for i in 0..95 {
        let x = i as f32 * 11. - slide(0., 446., travel).abs() % 11.;
        p.egg(x, 440., 2.4, 1.15, 0., 0x86552e, 0.69);
        p.egg(x + 4., 450., 2.5, 1.18, 0., 0x744226, 0.66)
    }
    p.rect(0., 455., 1020., 3.2, 0x79502c);
    // The trees are beyond the fence. Their trunks, crowns and cast
    // shadows travel as a unit at the depth of the verge.
    for j in 0..7 {
        let x = slide(1227. + j as f32 * 143., 294., travel);
        if !(-235. ..1211.).contains(&x) {
            continue;
        }
        let y = crown_top(j);
        let w = 9. + rnd(j + 6) * 6.;
        taper(
            p,
            (x, 294.),
            (x + 3., y + 65.),
            (x - 18., y),
            w,
            5.,
            0x473634,
        );
        for k in 0..3 {
            let (dx, dy) = branch(k);
            let u = x + dx;
            let h = y + dy;
            taper(
                p,
                (x, 228.),
                (x + 4., h + 53.),
                (u, h),
                w * 0.52,
                2.,
                0x403634,
            );
            for i in 0..3 {
                let b = quad((x, 228.), (x + 4., h + 53.), (u, h), 0.5 + i as f32 * 0.19);
                let side = if i % 2 == 0 { 1. } else { -1. };
                let v = (
                    b.0 + side * (17. + rnd(13 * i + j) * 23.),
                    b.1 - 20. - rnd(j * 32 + i) * 33.,
                );
                p.line(b, v, 2.4, 0x44332e);
            }
        }
    }
    let left = slide(TREES, 294., travel);
    p.area(left, 0., 1020., 281., |x, y, b| {
        let [cover, light, glint] = base.at(x - left, y + 307.);
        let foliage = grad(0x1d2827, 0x928451, light * light);
        mix(b, mix(foliage, c(0xffc475), glint), cover)
    });
    let depot_x = slide(472., FLOOR, travel);
    if depot_x > -67. {
        depot(p, depot_x)
    }
    // The fence and the corner of the building have one fixed relation.
    for j in 0..9 {
        let x = depot_x + 5. + 244. * j as f32;
        if !(-255. ..1100.).contains(&x) {
            continue;
        }
        // Project the shadow of each rail onto the receding platform,
        // starting at its own foot. A post and its shadow must not slide
        // relative to each other as the train pulls away.
        let shade = |a: f32, h: f32| {
            let y = FLOOR + h * 0.172;
            let u = (a - 510.) * (FEET - HORIZON) / (FLOOR - HORIZON);
            (510. + (u - 1.57 * h) * (y - HORIZON) / (FEET - HORIZON), y)
        };
        p.stroke(shade(x, 0.), shade(x, 68.), 4., 0x30222b, 0.47);
        p.stroke(shade(x, 68.), shade(x + 244., 68.), 1.92, 0x42343b, 0.43);
        for u in 1..16 {
            let a = x + u as f32 * 15.25;
            p.stroke(shade(a, 6.), shade(a, 68.), 1.54, 0x3c2a31, 0.35);
        }
        p.rect(x, 233., 6., 70., 0x263031);
        p.rect(x - 1., 298., 8., 5., 0x292c23);
        p.line((x, 235.), (x + 244., 235.), 4., 0x363939);
        p.line((x, 233.), (x + 244., 233.), 1.36, 0xecc893);
        for u in 1..16 {
            p.rect(x + u as f32 * 15.25, 238., 2.2, 56., 0x353837)
        }
        p.rect(x, 246., 244., 3., 0x353837);
        p.rect(x, 291., 244., 4., 0x303433);
    }
    for i in 0..164 {
        let u = 545. + 1699. * rnd(i + 51);
        let x = slide(u, 302., travel);
        if x > 1026. || x < -5. {
            continue;
        }
        let h = 2. + 14. * rnd(i + 417) * noise(0.013 * u, 4.);
        for dx in [-3.6, 0.01, 4.2] {
            let col = if rnd(i + 96) > 0.48 {
                0x756039
            } else {
                0x4f4e2f
            };
            p.stroke(
                (x, 303.),
                (x + dx, 303. - h * (0.64 + rnd(i))),
                1.33,
                col,
                0.9,
            );
        }
    }
    nameboard(p, travel);
}

fn pair(p: &mut Art, x: f32, t: f32) {
    let f = Frame::new((x, FEET), 1.31, 0.);
    let look = ease(0.37, 2., t) * ease(6., 4.18, t);
    let wind = 0.58 * (2.9 * t).sin() + 0.4 * (t * 4.29 + 0.27).sin();
    // Use this very pose to cast the two long shadows. The child's
    // hand, suitcase, scarf and feet all move with their projections.
    let street = p.clone();
    for (heel, knee, hip) in [(-8., -6., -7.), (9.4, 6., 7.)] {
        f.shape(
            p,
            &[
                (hip - 6., -73.),
                (hip + 6., -74.),
                (knee + 5., -42.),
                (heel + 3.1, -6.),
                (heel - 3.54, -5.),
                (knee - 5., -42.),
            ],
            0x281e28,
        );
        f.shape(
            p,
            &[
                (heel - 4., -10.),
                (heel + 3.3, -10.),
                (heel + 5., -5.),
                (heel + 12., -2.7),
                (heel + 11., 0.),
                (heel - 4.8, 0.),
            ],
            0x1d1720,
        )
    }
    let air = 0.65 * (t * 1.67).sin();
    let hand = (37.2 + 1.1 * look, -88. + 1.85 * air);
    // Sleeves end on either side of the same joined hands.
    let arm = |p: &mut Art, a: Pt, l: f32, w: f32, col: u32, side: f32| {
        let b = elbow(a, hand, l, l * 0.91, side);
        let cuff = point(b, hand, 0.86);
        f.line(p, cuff, hand, w * 0.51, 0x6a3d2c, 0.99);
        for (u, v, r1, r2) in [(a, b, w, w * 0.82), (b, cuff, w * 0.82, w * 0.62)] {
            let q = Frame::to(f.at(u.0, u.1), f.at(v.0, v.1), 1.31);
            q.shape(
                p,
                &[
                    (-r1, -0.04),
                    (r1, -0.04),
                    (r2, 0.99),
                    (-r2, 1.02),
                    (-r1, 0.47),
                ],
                col,
            );
            f.spot(p, u.0, u.1, r1, r1, col, 1.)
        }
    };
    arm(p, (13.8, -127. + air), 25.7, 6.53, 0x84232b, 1.);
    let coat = Frame::new(f.at(0., -87.), 1.31, air * 0.014);
    coat.shape(
        p,
        &[
            (-6., -58.),
            (6.6, -58.),
            (9., -47.),
            (16., -41.),
            (16., -23.),
            (14., -10.),
            (18., 14.),
            (25., 37.),
            (6., 40.),
            (-21. + wind * 2., 37.),
            (-29. + 3.9 * wind, 34.),
            (-18., 5.),
            (-15., -15.),
            (-18., -35.),
            (-13., -44.),
            (-7., -47.),
        ],
        0x941b27,
    );
    coat.wash(
        p,
        &[
            (-17., -35.),
            (-11., -41.),
            (1., -40.),
            (-3., -4.),
            (-12., 28.),
            (-29. + 3.3 * wind, 34.),
            (-18., -2.),
        ],
        0xdb332b,
        0.45,
    );
    coat.curve(p, (-16., -35.), (-20., -40.), (-7., -46.), 1.36, 0xffbf73);
    let h = Frame::new(
        f.at(0.9 + 2.7 * look, -152.8 + 1.47 * look + air),
        1.38,
        0.1 + 0.26 * look,
    );
    h.shape(
        p,
        &[
            (-5., 8.),
            (-8., 2.),
            (-8., -6.),
            (-3., -10.),
            (4., -10.),
            (8.7, -6.),
            (9., -1.),
            (11., 2.),
            (8.9, 3.),
            (7., 8.4),
            (4., 8.7),
            (4.1, 15.),
            (-5.4, 14.),
        ],
        0x633827,
    );
    h.shape(
        p,
        &[
            (-7.3, 7.),
            (-10.7, 1.),
            (-10., -6.),
            (-5., -11.),
            (2., -12.4),
            (8.2, -9.6),
            (9.6, -5.7),
            (6.1, -5.5),
            (2.6, -1.),
            (1., 4.),
            (-3.7, 8.5),
        ],
        0x2a1922,
    );
    h.spot(p, -10.7, 1.3, 5.63, 6.5, 0x2a1922, 1.);
    h.curve(p, (-10., -6.), (-6., -13.), (3., -12.7), 1., 0xffb867);
    // A narrow line of sun on the far shoulder and coat hem.
    coat.curve(p, (8., -46.), (20., -43.), (17., -30.), 1.54, 0xf0773e);
    coat.curve(p, (15., -4.), (20., 16.), (24., 32.), 1.22, 0xff9254);
    coat.wash(
        p,
        &[(-6., -34.), (-7., -9.), (-11., 31.), (-4., 20.), (3., -4.)],
        0x5c0c20,
        0.29,
    );
    // A soft scarf moves at its free end; the bag remains supported.
    coat.shape(
        p,
        &[
            (-6., -51.),
            (6., -50.),
            (10., -45.),
            (4., -42.),
            (-11., -46.),
        ],
        0xd17a38,
    );
    coat.wash(
        p,
        &[
            (-7., -48.),
            (-22., -44.),
            (-36., -47. + wind * 5.),
            (-45., -44. + wind * 8.),
            (-34., -43. + wind * 5.),
            (-21., -40.),
            (-9., -42.),
        ],
        0xfaac59,
        0.91,
    );
    f.shape(
        p,
        &[
            (-12., -130. + air),
            (-6., -126.),
            (-9., -103.),
            (-13., -82.),
            (-20., -82.),
            (-21., -100.),
            (-19., -124.),
        ],
        0x9b222b,
    );
    f.line(p, (-16., -82.), (-17., -78.), 5.92, 0x6c3e2e, 1.);
    f.curve(p, (-24., -71.), (-17., -89.), (-10., -71.), 1.63, 0x38222a);
    f.shape(
        p,
        &[(-32., -70.), (-5., -70.), (-2., -49.), (-33., -49.)],
        0x482627,
    );
    f.line(p, (-31., -69.), (-7., -69.), 1.72, 0xac6840, 0.89);
    // The child's weight shifts over the stationary heels.
    for (heel, dx) in [(67., -1.), (80., 1.)] {
        f.shape(
            p,
            &[
                (heel - 5., -54.),
                (heel + 5., -54.),
                (heel + 4., -5.),
                (heel - 4., -6.),
            ],
            0x222334,
        );
        f.shape(
            p,
            &[
                (heel - 3.4, -9.),
                (heel + 3., -8.),
                (heel + 4., -3.),
                (heel - 7., 0.),
                (heel - 9., -0.63),
                (heel - 6., -4. + dx),
            ],
            0x161622,
        );
    }
    arm(p, (60., -80.1), 14.7, 4.86, 0x1e4950, -1.);
    let body = Frame::new(f.at(72., -51.), 1.31, -0.049 * look);
    body.shape(
        p,
        &[
            (-4., -40.),
            (-11., -34.),
            (-14., -27.),
            (-12., -7.),
            (-15., 8.),
            (12., 8.),
            (14., -9.),
            (12., -29.),
            (5., -37.),
            (4., -41.),
        ],
        0x1b4352,
    );
    body.line(p, (10., -27.), (14., -5.), 8.69, 0x184051, 1.);
    body.line(p, (14., -2.), (13., 2.), 5.11, 0x794634, 0.94);
    let ch = Frame::new(
        f.at(70. - 1.49 * look, -96. + air),
        1.31,
        0.17 + 0.28 * look,
    );
    ch.shape(
        p,
        &[
            (-9., -3.),
            (-10., 1.),
            (-8., 2.8),
            (-7., 6.1),
            (-3., 6.7),
            (-3., 11.),
            (5., 10.),
            (9., 3.),
            (9., -5.),
            (2., -10.),
        ],
        0x5f3b2e,
    );
    ch.spot(p, 1., -4., 10.4, 8.3, 0x182439, 1.);
    ch.line(p, (-15., -3.), (7., -3.), 3.42, 0x142232, 1.);
    ch.curve(p, (-8., -9.), (-3., -14.), (2., -12.), 1.2, 0xf6c776);
    f.spot(p, hand.0, hand.1, 4.87, 3.8, 0x764230, 1.);
    f.line(p, hand, (hand.0 - 2.1, hand.1 - 1.6), 1.53, 0xd18c52, 0.87);
    if x < -131. {
        return;
    }
    let group = p.clone();
    p.area(x - 311., FEET, x + 126., FEET + 46., |u, y, b| {
        let h = (y - FEET).max(0.) / 0.187;
        let mut k = 0.;
        for r in [-2.4, -1.2, 0., 1.2, 2.4] {
            let v = h + r * (0.61 + 0.0081 * h);
            let a = u + 1.04 * v;
            if a < 1. || a > 1019. {
                continue;
            }
            let src = group.at(a, FEET - v);
            let bg = street.at(a, FEET - v);
            k += ease(
                0.07,
                0.41,
                (bg[0] - src[0]).abs() + (bg[1] - src[1]).abs() + (bg[2] - src[2]).abs(),
            )
        }
        mix(b, c(0x302336), k * 0.119)
    });
    for a in [-8., 9.4, 67., 80.] {
        let (u, v) = f.at(a, 0.);
        p.egg(u, v, 13., 2.51, 0., 0x211c23, 0.69)
    }
}

fn buckets(p: &mut Art, travel: f32) {
    for i in 0..2 {
        let x = slide(736. + 42. * i as f32, 414., travel);
        if x < -60. {
            continue;
        }
        p.egg(x - 22., 418., 36., 4., -0.125, 0x563325, 0.52);
        p.poly(
            &[
                (x - 18., 377.),
                (x + 18., 377.),
                (x + 13.7, 414.),
                (x - 13.7, 414.),
            ],
            if i == 0 { 0xa84320 } else { 0x415767 },
        );
        p.glow(x + 10., 393., 10., 21., 0xffcd86, 0.53);
        p.stroke((x + 17., 378.), (x + 13.5, 413.), 1.85, 0xffd69a, 0.82);
        p.oval(x, 377., 18.7, 4.45, 0xfed294);
        p.oval(x, 377., 17., 3., 0x432924);
        p.arc(x, 382., 15., 12., 0., PI, 1.39, 0xe4c592);
    }
}

// The retaining face is in shadow. Ballast and sleepers start at its
// foot, on a lower plane than the platform, with the same horizon.
fn track(p: &mut Art, travel: f32) {
    const LIP: f32 = 458.;
    const BED: f32 = 511.;
    let edge = slide(0., LIP, travel);
    p.fade(0., LIP, 1020., BED - LIP, 0x645249, 0x493937);
    p.area(0., 435., 1020., BED, |x, y, b| {
        let dx = x - edge;
        let joint = (dx + 41.).rem_euclid(158.);
        let streak = noise(dx * 0.044, y * 0.012);
        let gnarl = noise(dx * 0.31, y * 0.23);
        if y < LIP {
            let dirt = ease(0.52, 0.12, gnarl * 0.7 + streak * 0.3);
            return mul(b, 0.963 - 0.29 * dirt - 0.31 * ease(3., 0., joint));
        }
        let seam = 0.37 * ease(3.2, 0., joint);
        let leak = 0.28 * ease(0.43, 0.17, streak) * ease(510., 473., y);
        let shadow = 0.34 * ease(485., 462., y);
        mul(
            b,
            0.86 + 0.39 * streak + 0.28 * gnarl - seam - leak - shadow,
        )
    });
    p.rect(0., 458., 1020., 3., 0x9a775c);
    p.rect(0., 462., 1020., 7., 0x292326);
    p.boxa(0., 470., 1020., 2., 0x9a7858, 0.61);
    p.area(0., BED, 1020., 562., |x, y, _| {
        let u = (x - 510.) * (FEET - HORIZON) * (BED - HORIZON) / ((LIP - HORIZON) * (y - HORIZON))
            + travel;
        let piece = u.rem_euclid(79.);
        let tie = (17. ..44.).contains(&piece) && y > 514.;
        let stone = noise(0.14 * u, 0.33 * y) + 0.38 * noise(0.073 * u, 0.19 * y);
        let k =
            0.66 + 0.42 * ease(510., 523., y) - 0.34 * ease(552., 539., y) * ease(534., 539., y);
        if tie {
            let cut = if piece > 41. { 0.38 } else { 0. };
            return mul(
                grad(
                    0x31292a,
                    0xb87a4c,
                    0.16 + 0.31 * noise(u * 0.53, y * 0.067) + cut,
                ),
                k,
            );
        }
        mul(grad(0x191c23, 0x978775, stone * 0.75), k)
    });
    p.fade(0., 528., 1020., 11., 0x604434, 0x35272a);
    p.rect(0., 527., 1020., 3.8, 0x98603f);
    p.rect(0., 527., 1020., 1.5, 0xc49965);
    p.rect(0., 538., 1020., 2.4, 0x74513b);
}

fn line_poles(p: &mut Art, travel: f32) {
    let last = slide(844., 281., travel);
    for j in 0..=4 {
        let x = last + 437. * j as f32;
        if x > 1098. || x < -445. {
            continue;
        }
        // Wires from the preceding span continue behind the station.
        if j == 0 {
            for h in [48., 58., 72.] {
                p.stroke(
                    (x - 460., h + 1.),
                    (x - 202., h + 14.),
                    1.26,
                    0x352d30,
                    0.77,
                );
                p.stroke((x - 202., h + 14.), (x + 14., h - 3.), 1.12, 0x352d30, 0.77)
            }
        }
        for h in [48., 58., 72.] {
            p.stroke((x - 19., h), (x + 18., h), 3., 0x4c3b32, 0.87);
            let mut a = (x + 14., h - 3.);
            for k in 1..=18 {
                let t = k as f32 / 18.;
                let b = (x + 14. + 437. * t, h - 3. + t * (1. - t) * (20. + h * 0.49));
                p.stroke(a, b, 1.04, 0x352d30, 0.77);
                a = b
            }
            p.rect(x + 11., h - 5., 5., 4., 0x514740)
        }
        p.line((x, 40.), (x, 288.), 6.3, 0x43332a);
        p.stroke((x + 3., 40.), (x + 3., 288.), 1.56, 0xe29d55, 0.79);
    }
}

pub(super) fn depart(p: &mut Art, base: &Art, t: f32) {
    let travel = (t - 2.85).max(0.).powi(2) * 13.2;
    let sun = 759. - 0.048 * travel;
    p.area(0., 0., 1020., FLOOR + 1., |x, y, _| {
        let u = x + travel * 0.048;
        mix(
            base.at(u, y),
            base.at((u - 957.).max(0.), y),
            ease(962., 1018., u),
        )
    });
    line_poles(p, travel);
    platform(p, base, travel);
    track(p, travel);
    if travel < 833. {
        pair(p, 559. - travel, t);
        buckets(p, travel);
    }
    for j in 0..3 {
        let x = slide(1148. + j as f32 * 741., 346., travel);
        if !(-107. ..1211.).contains(&x) {
            continue;
        }
        p.veil(
            &[
                (x - 9., 346.),
                (x + 10., 346.),
                (x - 226., 382.),
                (x - 243., 380.),
            ],
            0x382735,
            0.59,
        );
        p.rect(x - 7., 0., 15., 346., 0x29272b);
        p.rect(x + 6., 0., 2., 342., 0x9d8161);
        p.rect(x - 11., 316., 23., 30., 0x211c23);
        p.rect(x - 14., 340., 30., 7., 0x242026);
        for y in [86., 217., 314.] {
            p.rect(x - 10., y, 20., 5., 0x282428);
            p.rect(x - 10., y, 18., 1.62, 0x99805c)
        }
    }
    // Backlit specks stay with the platform, their highlights are directional.
    for i in 0..147 {
        let x = slide(2448. * rnd(i + 50), 333., travel) + t * (0.9 - 3.1 * rnd(i));
        let y = 283. + 115. * rnd(i + 720) + 6.36 * (t * 2.7 + rnd(i + 110) * TAU).cos();
        let k = ease(302., 12., (x - sun).abs());
        if k > 0.01 {
            p.egg(x, y, 1.2, 0.96, 0.08, 0xffe6a8, k * rnd(i + 71) * 0.88)
        }
    }
    let veil = ease(822., 1160., travel);
    p.glow(sun, 128., 402., 326., 0xffb56b, 0.24 - 0.17 * veil);
    p.glow(sun, 101., 408., 51., 0xffcc79, 0.16 - 0.11 * veil);
    p.all(|x, y, b| {
        let edge = ((x - 510.) / 710.).powi(2) + ((y - 292.) / 398.).powi(2);
        let lum = 0.29 * b[0] + 0.59 * b[1] + 0.12 * b[2];
        let dye = mix(
            mul(b, 1.05),
            grad(0x13202b, 0xffbc6d, lum),
            0.11 + 0.18 * ease(0.62, 0.15, lum),
        );
        let shade = noise(x * 0.006 + travel * 0.009, y * 0.007);
        mul(dye, (1.018 - 0.23 * edge) * (1. - 0.33 * shade * veil))
    });
    glazing(p, travel, t);
}

// A close view through the glass. The rays graze a narrow rubber gasket,
// recessed aluminium channel and the thin, out-of-focus inside sill.
fn glazing(p: &mut Art, travel: f32, t: f32) {
    let motion = ease(0., 347., travel);
    let drift = motion * (0.87 * (t * 2.39).sin() + 0.38 * (t * 4.75).cos());
    let light = 0.72 + 0.47 * noise(0.0083 * travel, 7.);
    p.all(|x, y, col| {
        let u = (x - 508.).abs() - 402.;
        let v = (y - 290. + drift).abs() - 197.;
        let d = u.max(0.).hypot(v.max(0.)) + u.max(v).min(0.) - 72.;
        let base = ease(3., -2., d);
        let q = x + 0.27 * y;
        let ghost = ease(0., 9., q - 174.) * ease(289., 268., q) * ease(435., 101., y);
        let stripe = ease(7., 0., (q - 298.).abs()) * ease(245., 5., y);
        let bright = ease(367., 887., x);
        let glare = mix(col, c(0xffe6c6), (0.075 * ghost + 0.087 * stripe) * light);
        let reflected = mix(
            glare,
            c(0x8db3cb),
            0.063 * ease(236., 0., x) * ease(318., 56., y),
        );
        let outside = mul(reflected, 1. - 0.49 * ease(-22., 2., d));
        if d < -3. {
            return outside;
        }
        let lower = ease(345., 556., y);
        let grain = noise(x * 0.24, y * 0.65) - 0.5;
        let groove = ease(3., 0., (d - 10.4).abs());
        let weather = grad(
            0x11151c,
            0x5c514b,
            lower * 0.48 + 0.11 * bright + 0.17 * grain,
        );
        let seal = mix(weather, c(0x070b12), groove);
        let edge = ease(1.6, 0., (d - 5.8).abs()) * 0.29 + ease(2., 0., (d - 13.6).abs()) * 0.64;
        let trim = grad(0x434047, 0xe7bd91, 0.24 + 0.63 * lower + 0.14 * grain);
        let inside = grad(
            0x28232b,
            0x917156,
            0.06 + 0.36 * light * lower + 0.19 * bright + 0.13 * grain,
        );
        let frame = if d < 14. {
            mix(seal, trim, edge)
        } else if d < 18. {
            mul(trim, 0.87)
        } else if d < 21. {
            mul(inside, 0.48)
        } else {
            inside
        };
        let frame = mul(frame, 0.91 + 0.13 * noise(y * 0.87, x * 0.16));
        let rail = ease(1.83, 0., (d - 27.).abs()) * lower;
        mix(mix(frame, c(0xe4b77a), rail * 0.76), outside, base)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_trim_covers_only_the_edges_during_departure() {
        for travel in [0., 428., 1638.] {
            let mut dark = Art::new(340, 200);
            let mut bright = dark.clone();
            bright.px.fill([1.; 3]);
            glazing(&mut bright, travel, 7.);
            glazing(&mut dark, travel, 7.);
            // Opposite landscapes share their carriage trim, but both
            // passengers and the platform edge stay in the clear opening.
            for (x, y) in [(12., 300.), (510., 8.), (1005., 300.), (510., 588.)] {
                assert_eq!(dark.at(x, y), bright.at(x, y));
            }
            for (x, y) in [(81., 233.), (555., 192.), (939., 446.), (510., 525.)] {
                assert!(bright.at(x, y)[0] - dark.at(x, y)[0] > 0.8);
            }
        }
    }
    #[test]
    fn the_nearer_edge_overtakes_the_family_and_station() {
        for d in [11., 250., 1140.] {
            let disp = |y| -slide(0., y, d);
            assert!(disp(440.) > disp(FEET));
            assert!(disp(FEET) > disp(FLOOR));
            assert!((disp(FEET) - d).abs() < 0.001)
        }
    }
}
