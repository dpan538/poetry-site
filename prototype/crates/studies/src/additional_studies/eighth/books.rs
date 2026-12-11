use super::*;

const GAP: f32 = 318.;
const HORIZON: f32 = 42.;
const VIEW: f32 = 548.;

// At floor level only the bottom two panels of the door are visible.
pub(super) fn doorway(p: &mut Art) {
    p.fade(0., 0., 1020., GAP, 0x89746b, 0x453944);
    p.rect(0., 247., 1020., 71., 0x473632);
    for (y, h, col) in [
        (245., 5., 0xcca480),
        (250., 6., 0x715048),
        (258., 2., 0x9a6f52),
        (304., 7., 0x33262b),
        (311., 7., 0x201e26),
    ] {
        p.rect(0., y, 1020., h, col)
    }
    p.rect(207., 0., 707., GAP, 0x13181c);
    p.fade(215., 0., 694., 307., 0x496a6d, 0x173537);
    for x in [282., 594.] {
        p.rect(x, -2., 247., 249., 0x142c32);
        p.rect(x + 4., -2., 237., 244., 0x668581);
        p.rect(x + 8., -2., 229., 240., 0x294a4c);
        p.rect(x + 14., -2., 216., 232., 0x192f35);
        p.fade(x + 19., -2., 206., 227., 0x3e6064, 0x27484b);
        p.poly(
            &[
                (x + 14., 230.),
                (x + 19., 224.),
                (x + 225., 224.),
                (x + 230., 230.),
            ],
            0x76908a,
        );
        p.line((x + 227., 0.), (x + 227., 226.), 3., 0x567978);
        p.boxa(x + 19., 0., 7., 225., 0x081b27, 0.22)
    }
    for (x, sgn) in [(207., -1.), (914., 1.)] {
        for (u, w, col) in [
            (0., 7., 0x171b23),
            (7., 5., 0x88624d),
            (12., 28., 0x573d36),
            (40., 4., 0x362a2a),
            (44., 5., 0x966d50),
            (49., 6., 0x44332f),
        ] {
            p.rect(x + sgn * u - w * (1. - sgn) * 0.5, 0., w, 318., col)
        }
    }
    p.area(0., 0., 1020., 308., |x, y, b| {
        let grain = noise(0.19 * x, 0.013 * y) + 0.55 * noise(0.57 * x, 0.015 * y);
        let sun = ease(-102., 31., y - x * 0.37 + 44.) * ease(243., 102., y - x * 0.37 + 44.);
        let worn = ease(260., 306., y) * ease(0.76, 0.97, noise(0.087 * x, 0.11 * y));
        mix(
            mul(b, 0.84 + 0.143 * grain + 0.21 * sun),
            c(0xb28152),
            0.55 * worn,
        )
    });
    p.rect(215., 306., 694., 5., 0x100f19);
    // Floorboards, the light under the door and the paper share a horizon.
    p.area(0., GAP, 1020., 600., |x, y, _| {
        let k = (GAP - HORIZON) / (y - HORIZON);
        let u = (x - VIEW) * k + VIEW;
        let v = 1100. * (1. - k);
        let board = ((u + 24.) / 112.).floor() as i32;
        let g = (u + 24.).rem_euclid(112.);
        let seam = (v + rnd(board) * 690.).rem_euclid(690.);
        let grain = noise(0.19 * u + 0.61 * noise(u * 0.038, v * 0.012), v * 0.013);
        let wood = grad(
            0x34212a,
            0xac6c50,
            0.27 + 0.31 * rnd(board) + 0.16 * grain + 0.12 * noise(u * 0.032, v * 0.004),
        );
        let join = ease(2.2, 0.7, g.min(112. - g)).max(ease(2., 0.4, seam.min(690. - seam)));
        mul(
            wood,
            (1. - 0.53 * join + 0.14 * ease(2., 0., (g - 3.).abs()))
                * (0.55 + 0.45 * ease(314., 502., y)),
        )
    });
    p.glow(158., 112., 324., 330., 0xf7a668, 0.22);
    p.egg(100., 390., 177., 32., 0.11, 0x170f21, 0.6);
    flowers(p);
    grain(p, 0.087)
}

fn flowers(p: &mut Art) {
    let stems = [
        (42., 116.),
        (82., 54.),
        (185., 88.),
        (239., 163.),
        (121., 132.),
        (174., 180.),
    ];
    for (j, (x, y)) in stems.into_iter().enumerate() {
        let a = j as i32;
        let foot = (127. + (rnd(a) - 0.5) * 50., 236.);
        p.curve(foot, (x + 6., y + 67.), (x, y), 4.3, 0x354932);
        leaf(
            p,
            (lerp(foot.0, x, 0.68), lerp(foot.1, y, 0.59)),
            56.,
            15.,
            -2.85 + 0.22 * a as f32,
            0x788249,
            0x2d523a,
        );
        leaf(
            p,
            (lerp(foot.0, x, 0.43), lerp(foot.1, y, 0.44)),
            61.,
            12.,
            -0.23 - 0.6 * rnd(a),
            0x6e773c,
            0x283c34,
        );
    }
    for (j, (x, y)) in stems.into_iter().enumerate() {
        for n in 0..15 {
            let a = n as f32 * 2.399 + j as f32;
            let r = 1. - 0.039 * n as f32;
            let (u, v) = rot(x, y, 22. * r, a);
            let col = [0x8c2635, 0xca4940, 0xe06a4c, 0x9e2a36, 0xee8157][(n + j) % 5];
            p.egg(u, v, 17. * r, 12. * r, a + 0.8, col, 1.);
            p.stroke((x, y), (u, v), 1.3, 0xffbb84, 0.48);
        }
        p.oval(x, y, 7., 6., 0x702d2b);
        for n in 0..12 {
            let (u, v) = rot(x, y, 6. * rnd(n), 2.4 * n as f32);
            p.oval(u, v, 1.9, 1.3, 0xffbd59)
        }
    }
    // A ribbed stoneware pot, resting on the near side of the jamb.
    p.egg(126., 384., 91., 16., 0., 0x1e1321, 0.84);
    p.oval(126., 231., 59., 11., 0x32262a);
    p.area(23., 229., 229., 402., |x, y, b| {
        let w = 51. + 44. * ease(236., 285., y) - 27. * ease(294., 390., y);
        let d = (x - 126.) / w;
        if d.abs() > 1. {
            return b;
        }
        let curve = (1. - d * d).sqrt();
        let v = y - 11. * curve;
        if !(230. ..=377.).contains(&v) {
            return b;
        }
        let ridge = (d.asin() * 32.).cos();
        let albedo = grad(
            0x243b3c,
            0x84b1a3,
            0.11 + 0.79 * curve - 0.28 * d + 0.052 * ridge,
        );
        let glaze = 0.27 * ease(0.24, 0., (d + 0.53).abs()) * ease(379., 260., y);
        let band = ease(2., 0., (v - 269.).abs()) + ease(2., 0., (v - 274.).abs());
        mix(
            mul(albedo, 0.67 + 0.32 * ease(382., 284., v)),
            c(0xffdfae),
            glaze + 0.48 * band,
        )
    });
    p.arc(126., 231., 55., 11., 0., PI, 9., 0x8ba59b);
    p.arc(126., 229., 55., 11., 0., PI, 2., 0xffdfa1)
}

// The leading edge passes under the door first. Once released, friction
// slows the note to rest. No part of it can be drawn on the door itself.
fn advance(t: f32) -> f32 {
    0.074 * ease(3., 4.35, t) + 0.24 * ease(4.8, 7.16, t)
}
pub(super) fn invite(p: &mut Art, _: &Art, t: f32) {
    let front = advance(t);
    let arrive = ease(0.3, 2.95, t);
    let leave = ease(8.42, 11.59, t);
    let a = 1070. - 555. * arrive - 460. * leave;
    let b = 1180. - 540. * ease(1.05, 3.54, t) - 688. * ease(9., 12.66, t);
    let light = |u: f32, pen: f32| {
        let shade = |x: f32| ease(35. + pen, 18., (x - u).abs());
        (1. - 0.92 * shade(a)) * (1. - 0.82 * shade(b)) * ease(212., 234., u) * ease(912., 893., u)
    };
    p.area(211., 311., 912., GAP, |x, y, _| {
        grad(0x341e22, 0xffe6a3, light(x, 12.) * ease(310., 315., y))
    });
    p.area(0., GAP, 1020., 600., |x, y, b| {
        let k = (GAP - HORIZON) / (y - HORIZON);
        let u = (x - VIEW) * k + VIEW;
        let v = 1. - k;
        let beam = light(u, 15. + v * 166.);
        let spill = (0.08 + 0.83 * (-12. * v).exp() + 0.14 * ease(0.55, 0.06, v)) * beam;
        let wood = mix(
            b,
            c(0xffbb66),
            spill * (0.8 + 0.16 * noise(u * 0.062, v * 9.)) * ease(201., 252., x),
        );
        let dx = u - 565. - v * 118.;
        let dy = front - v - dx * 0.000105;
        let side = 113. - dx.abs();
        let front_edge = dy * 1100.;
        let back = (0.205 - dy) * 1100.;
        let edge = side.min(front_edge).min(back);
        if front <= 0. || edge < -9. {
            return wood;
        }
        let shadow = mul(wood, 1. - 0.58 * ease(-8., 1., edge));
        if edge < -1. {
            return shadow;
        }
        let paper = grad(
            0x8e715e,
            0xffe6b9,
            0.45 + 0.13 * beam
                + 0.15 * noise(0.032 * dx, v * 130.)
                + 0.12 * hash(x as i32, y as i32),
        );
        let flap = dy - 0.112 * (1. - dx.abs() / 113.);
        let fold = ease(0.012, 0.0, flap.abs());
        let overlap = ease(0.005, -0.004, flap);
        let shade =
            0.90 - 0.26 * fold + 0.083 * overlap + 0.035 * ease(0.003, 0., (flap + 0.006).abs());
        let note = mul(paper, shade * (0.69 + 0.31 * ease(0.0, 0.08, v)));
        let seam = (dy - 0.205 + 0.10 * (1. - dx.abs() / 113.)).abs();
        let note = mul(note, 1. - 0.19 * ease(0.009, 0.001, seam) * (1. - overlap));
        // A flat paper seal on the flap shares its angle, depth and shadow.
        let sy = (dy - 0.11) * 1100.;
        let r = dx.hypot(sy);
        let stamp = grad(0x822032, 0xd95639, 0.5 + sy / 39. + 0.1 * noise(dx, sy));
        let stamp = mix(stamp, c(0xfacc8e), 0.7 * ease(1.95, 0.0, (r - 12.).abs()));
        let sealed = mix(note, stamp, ease(16.5, 15., r));
        mix(shadow, sealed, ease(-1., 0.75, edge))
    });
    for j in 0..42 {
        let x = 233. + rnd(j) * 645. + (t * 0.62 + j as f32).sin() * 9.;
        let y = 313. + (hash(j, 8) * 188. - t * 3.4).rem_euclid(188.);
        p.glow(
            x,
            y,
            2.2,
            2.,
            0xffdd9b,
            0.29 * ease(499., 335., y) * ease(313., 337., y) * light(x, 50.),
        )
    }
}
