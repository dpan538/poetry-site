//! A winter village painted in layers. The banks and bridge stay on the
//! plate, while the current, glints, light in the windows and snowfall move.
use super::figure::*;
use super::*;

fn bare(p: &mut Art, x: f32, y: f32, h: f32, id: i32, col: u32) {
    fn limb(p: &mut Art, a: Pt, r: f32, angle: f32, w: f32, id: i32, n: i32, col: u32) {
        let e = rot(a.0, a.1, r, angle);
        let b = rot(a.0, a.1, r * 0.48, angle + 0.39 * (rnd(id - 37) - 0.5));
        taper(p, a, b, e, w, w * 0.56, col);
        if w > 2.9 {
            p.stroke(
                shift(a, -w * 0.31, -0.85),
                shift(b, -w * 0.22, -0.58),
                0.19 * w,
                0xb7bed1,
                0.84,
            )
        }
        if n == 0 {
            if rnd(id) > 0.55 {
                p.egg(e.0, e.1, 1.3, 1.1, 0., 0xfff9ea, 0.82)
            }
            return;
        }
        let sign = if rnd(id - 261) < 0.5 { -1. } else { 1. };
        let scale = 0.71 + 0.19 * rnd(id * 3);
        limb(
            p,
            e,
            r * scale,
            angle + 0.42 * (rnd(id + 1) - 0.5),
            w * 0.61,
            id * 3 + 17,
            n - 1,
            col,
        );
        limb(
            p,
            quad(a, b, e, 0.69),
            r * (0.46 + 0.33 * rnd(id)),
            angle + sign * (0.39 + 0.59 * rnd(id + 10)),
            w * 0.52,
            id * 3 + 2,
            n - 1,
            col,
        );
        if n > 1 {
            limb(
                p,
                e,
                r * 0.56,
                angle - sign * (0.33 + 0.48 * rnd(id + 7)),
                w * 0.43,
                id * 3 + 4,
                n - 2,
                col,
            )
        }
    }
    limb(
        p,
        (x, y),
        h * 0.275,
        -1.55 + (rnd(id + 8) - 0.5) * 0.24,
        h * 0.055,
        id,
        7,
        col,
    )
}

fn fir(p: &mut Art, x: f32, y: f32, h: f32, seed: i32, far: bool) {
    let lit = !far && matches!(seed, 49 | 28 | 107 | 40 | 109 | 143);
    let w = h * (if lit { 0.243 } else { 0.177 } + 0.094 * rnd(seed));
    let dark = if far { 0x364761 } else { 0x121f32 };
    let needles = if far { 0x546a82 } else { 0x193941 };
    if !far {
        p.egg(
            x - w * 0.94,
            y + h * 0.016,
            1.51 * w,
            h * 0.055,
            -0.073,
            0x405889,
            0.22,
        );
        p.glow(x, y, w * 0.84, h * 0.063, 0x223447, 0.56);
        p.egg(x - w * 0.19, y, w * 0.42, h * 0.025, 0.08, 0x607a97, 0.42)
    }
    let left = x + 0.097 * w * (rnd(seed + 79) - 0.5);
    taper(
        p,
        (x, y),
        (x - 0.036 * w, y - 0.55 * h),
        (left, y - h),
        h * 0.048,
        h * 0.004,
        0x382a2a,
    );
    // Each lower branch is broader. Boughs bow under the weight of the
    // powder, leaving their undersides dark and their ends turned up.
    let rows = if h > 236. {
        41
    } else if h > 94. {
        24
    } else {
        15
    };
    for k in 0..rows {
        let id = seed * 117 + k;
        let v = (k as f32 + 0.31) / rows as f32;
        let a = (lerp(x, left, v), y - h * (0.16 + 0.84 * v));
        let breadth = w * (0.061 + (1. - v) * (0.68 + 0.33 * rnd(id)));
        for sign in [-1., 1.] {
            let r = breadth * (0.68 + 0.46 * rnd(id + 61 * sign as i32));
            let dy = h * (0.016 + 0.069 * (1. - v) * rnd(73 + id));
            let b = shift(a, r * 0.63 * sign, dy * 1.14);
            let end = shift(a, sign * r, dy * 0.79);
            let thick = h * (0.013 + 0.019 * rnd(id + 58)) * (1.17 - 0.78 * v) + 0.51;
            let col = if rnd(id + 42) > 0.52 { needles } else { dark };
            taper(p, a, b, end, thick, 0.6, col);
            for j in 0..10 {
                let u = (j as f32 + rnd(id * 11 + j)) * 0.10;
                let branch = quad(a, b, end, u);
                let angle = sign * (rnd(j + id + 80) * 0.8 - 0.22);
                let len = thick * (1.07 + 0.8 * rnd(id * 13 + j)) * (1. - u * 0.68);
                p.egg(
                    branch.0,
                    branch.1 + len * 0.23,
                    len,
                    len * 0.39,
                    angle,
                    col,
                    0.88,
                );
                let t = id * 79 + j * 17 + sign as i32;
                if rnd(t) > 0.29 + v * 0.19 {
                    let snow = if rnd(t + 21) > 0.46 {
                        0xf6f5ee
                    } else {
                        0xb3c6d6
                    };
                    p.egg(
                        branch.0,
                        branch.1 - len * 0.21,
                        len * 0.93,
                        len * 0.26,
                        angle,
                        0x8196b2,
                        0.89,
                    );
                    p.egg(
                        branch.0,
                        branch.1 - len * 0.34,
                        len * 0.79,
                        len * 0.24,
                        angle,
                        snow,
                        0.96,
                    );
                    if h > 80. {
                        p.egg(
                            branch.0 + sign * len * 0.66,
                            branch.1 - len * 0.21,
                            len * 0.23,
                            len * 0.29,
                            0.1,
                            snow,
                            0.96,
                        )
                    }
                }
            }
            if lit && rnd(id * 19 + sign as i32) > 0.38 {
                // Pick the lamp's socket on this bough, not on a cone
                // enclosing the tree. Snow may occlude part of the bulb.
                let a = quad(a, b, end, 0.28 + 0.59 * rnd(id * 3 + sign as i32));
                let col = match (k + seed) % 5 {
                    1 => 0xe44222,
                    2 => 0xffeb93,
                    _ => 0xffb836,
                };
                p.glow(a.0, a.1 + 1., 5., 5., col, 0.54);
                p.oval(a.0, a.1 + 1., 1.23, 1.4, col);
                p.oval(a.0, a.1 + 0.51, 0.77, 0.82, 0xfffaeb);
            }
        }
    }
}
mod houses;
use houses::ROW;

fn lancet(p: &mut Art, f: Frame, x: f32, base: f32, w: f32, h: f32, col: u32) {
    let shoulder = base - h + w * 1.35;
    f.poly(
        p,
        &[
            (x - w, base),
            (x - w, shoulder),
            (x - w * 0.68, shoulder - w * 0.66),
            (x, base - h),
            (x + w * 0.68, shoulder - w * 0.66),
            (x + w, shoulder),
            (x + w, base),
        ],
        col,
    )
}
fn chapel(p: &mut Art, x: f32, y: f32) {
    let f = Frame::new((x, y), 1., 0.);
    // Choir and nave recede to the right of the stone entrance.
    f.poly(
        p,
        &[(42., 0.), (103., -13.), (103., -80.), (43., -86.)],
        0x725665,
    );
    f.poly(
        p,
        &[
            (-52., 0.),
            (-52., -81.),
            (0., -149.),
            (52., -81.),
            (52., 0.),
        ],
        0xc99577,
    );
    f.poly(
        p,
        &[(0., -149.), (58., -145.), (112., -80.), (52., -80.)],
        0x383145,
    );
    f.poly(
        p,
        &[(0., -153.), (58., -149.), (112., -85.), (52., -85.)],
        0xc8d7e8,
    );
    f.line(p, (0., -154.), (58., -150.), 5., 0xfff8ea, 1.);
    for k in 0..18 {
        let h = k as f32 * 4.;
        f.line(
            p,
            (54., -10. - h),
            (102., -19. - h * 0.83),
            1.1,
            0x34263b,
            0.35,
        );
    }
    for k in 0..3 {
        let a = 61. + 16. * k as f32;
        let y = -19. - k as f32 * 3.1;
        lancet(p, f, a, y, 6., 47. - 2. * k as f32, 0x362739);
        lancet(p, f, a, y - 2., 3.4, 41. - 2. * k as f32, 0xfab257);
        f.line(p, (a, y - 2.), (a, y - 32.), 1.1, 0x593039, 1.);
    }
    for j in 0..22 {
        let h = -6. - j as f32 * 6.;
        let w = 51_f32.min((150. + h) * 0.76);
        f.line(p, (-w, h), (w, h), 0.89, 0x72575a, 0.5);
        for k in -3..3 {
            let u = (k as f32 + 0.5 * (j % 2) as f32) * 15.;
            if u.abs() < w {
                f.line(p, (u, h), (u, h + 5.), 0.86, 0x775455, 0.47)
            }
        }
    }
    for side in [-1., 1.] {
        let b = side * 48.;
        f.line(p, (b, -81.), (b, 0.), 10., 0x6a4440, 1.);
        f.line(p, (b - 2., -78.), (b - 2., 0.), 4.6, 0xe8c69b, 1.);
        for h in [-67., -25., -8.] {
            f.line(p, (b - 7., h), (b + 7., h), 3., 0x463241, 1.);
            f.line(p, (b - 7., h - 2.), (b + 7., h - 2.), 2.52, 0xfff7e9, 1.)
        }
        f.line(p, (0., -149.), (side * 59., -73.), 8.7, 0x37283a, 1.);
        f.line(p, (0., -154.), (side * 59., -78.), 5.4, 0xfff4dd, 1.);
        f.line(p, (0., -137.), (side * 42., -81.), 2.2, 0xfbd3a5, 0.91);
        let u = side * 32.;
        lancet(p, f, u, -13., 8.5, 52., 0x4c3040);
        lancet(p, f, u, -16., 5.8, 45., 0xffb33e);
        f.line(p, (u, -15.), (u, -54.), 1.8, 0x332333, 1.);
        for h in [-28., -41.] {
            f.line(p, (u - 6., h), (u + 6., h), 1.8, 0x432132, 1.)
        }
    }
    f.spot(p, 0., -89., 20.5, 20.5, 0xffdfae, 1.);
    f.spot(p, 0., -89., 18., 18., 0x362137, 1.);
    for k in 0..8 {
        let (u, v) = rot(0., -89., 11., k as f32 * TAU / 8.);
        f.spot(
            p,
            u,
            v,
            3.69,
            3.69,
            if k % 2 == 0 { 0xffad38 } else { 0xf66b44 },
            1.,
        );
    }
    f.spot(p, 0., -89., 5., 5., 0xffe6a3, 1.);
    for (w, h, col) in [
        (23., 64., 0x986955),
        (20., 60., 0x4e3241),
        (17., 55., 0xffb648),
        (14., 49., 0x532c30),
    ] {
        lancet(p, f, 0., -3., w, h, col)
    }
    f.line(p, (0., -5.), (0., -49.), 1.9, 0x28182a, 1.);
    for i in [-1., 1.] {
        f.spot(p, i * 3., -23., 1.1, 1.45, 0xffc671, 1.);
        for v in [-12., -30.] {
            f.line(p, (i * 4., v), (i * 13., v), 1.8, 0x271c2c, 1.);
        }
    }
    for k in 0..4 {
        let h = k as f32 * 2.7 - 3.;
        let w = 22. + k as f32 * 2.2;
        f.line(p, (-w, h), (w, h), 3., 0x655263, 1.);
        f.line(p, (-w, h - 1.), (w, h - 1.), 1.2, 0xe6e1d8, 1.);
    }
    // A cross above the west door, distinct from the steeple finial.
    f.line(p, (0., -153.), (0., -177.), 3.8, 0x352333, 1.);
    f.line(p, (-7., -169.), (7., -169.), 3.3, 0x352333, 1.);
    p.glow(x, y - 89., 38., 38., 0xff9f3c, 0.23);
}

fn belfry(p: &mut Art, x: f32, y: f32) {
    let f = Frame::new((x, y), 1., 0.);
    // The stone chapel touches the clock tower on its left side.
    chapel(p, x + 82., y + 11.);
    f.poly(
        p,
        &[(-27., 0.), (26., 0.), (24., -158.), (-23., -158.)],
        0xc29776,
    );
    f.poly(
        p,
        &[(23., 0.), (31., -7.), (29., -155.), (23., -158.)],
        0x72535b,
    );
    f.poly(
        p,
        &[(-19., -3.), (16., -3.), (16., -140.), (-18., -140.)],
        0xe8c59d,
    );
    for j in 0..27 {
        let y = -154. + j as f32 * 5.6;
        let u = if j % 2 == 0 { 7. } else { 10. };
        for a in [-23., 23.] {
            let sign = if a < 0. { 1. } else { -1. };
            f.line(p, (a, y), (a + u * sign, y), 4.4, 0x76505b, 0.65);
            f.line(p, (a, y - 2.), (a + u * sign, y - 2.), 0.8, 0xffdcad, 0.75)
        }
    }
    for i in [26.] {
        f.line(p, (i, -134.), (i, -119.), 3.8, 0x332333, 1.);
    }
    // The spire rises over the dial. Taper both facets about the
    // tower axis, with horizontal bands whose ends stay on the ribs.
    let apex = (0., -224.);
    for sign in [-1., 1.] {
        f.poly(
            p,
            &[apex, (sign * 30., -158.), (0., -158.)],
            if sign < 0. { 0x35405a } else { 0x272339 },
        );
        f.line(p, apex, (sign * 29., -158.), 2., 0x282436, 1.);
        f.line(p, apex, (sign * 14., -158.), 1.52, 0x697189, 1.);
    }
    f.line(p, apex, (0., -158.), 1.7, 0xa1999b, 0.84);
    f.line(p, (-2., -219.), (-28., -160.), 2.6, 0xe5eff8, 0.91);
    f.line(p, (0., -224.), (0., -246.), 2.7, 0x232036, 1.);
    f.line(p, (-7., -239.), (7., -239.), 2.5, 0x232036, 1.);
    f.spot(p, 0., -224., 3.8, 3.8, 0xc18939, 1.);
    f.spot(p, -0.6, -225., 1.61, 1.61, 0xffd26e, 1.);
    for h in [-185., -165.] {
        let w = (224. + h) * 30. / 66.;
        f.line(p, (-w, h), (w, h), 3., 0x17192b, 1.);
        f.line(p, (-w, h - 1.), (w, h - 1.), 1.36, 0xd1d8dd, 0.99);
    }
    for (dy, r) in [(-158., 29.), (-143., 25.), (-82., 27.), (-75., 27.)] {
        f.line(p, (-r, dy), (r, dy), 5., 0x452a39, 1.);
        f.line(p, (-r, dy - 3.), (r, dy - 3.), 3.34, 0xfff8ea, 1.);
        f.line(p, (r, dy), (r + 4., dy + 1.), 3., 0x492635, 1.)
    }
    for i in -1..=1 {
        let u = i as f32 * 13.;
        f.line(p, (u, -134.), (u, -122.), 7., 0x3f2834, 1.);
        f.line(p, (u, -131.), (u, -122.), 3.9, 0xe89b35, 0.81);
        f.line(p, (u, -153.), (u, -147.), 3.6, 0x271f2b, 1.)
    }
    f.spot(p, 0., -102., 16.8, 16.8, 0x4f3543, 1.);
    f.spot(p, 0., -102., 14.4, 14.4, 0xffd078, 1.);
    for k in 0..12 {
        let u = TAU * k as f32 / 12.;
        f.line(
            p,
            rot(0., -102., 10., u),
            rot(0., -102., 13., u),
            1.72,
            0x493037,
            1.,
        )
    }
    for a in [-1.57, 0.66] {
        f.line(p, (0., -102.), rot(0., -102., 10., a), 1.96, 0x38212b, 1.)
    }
    f.spot(p, 0., -102., 2.2, 2.2, 0x352133, 1.);
    for u in [-16., -8., 0., 8., 16.] {
        f.line(p, (u, -152.), (u, -144.), 1.8, 0x37283b, 1.);
    }
    for v in [-70., -29.] {
        f.line(p, (-23., v), (24., v), 2., 0x774245, 1.);
        f.line(p, (-23., v - 1.6), (24., v - 1.6), 2., 0xffecdf, 1.)
    }
    f.line(p, (0., -58.), (0., -36.), 13., 0x4f3443, 1.);
    f.line(p, (0., -57.), (0., -37.), 7., 0xffb346, 1.);
    p.glow(x - 6., y - 43., 55., 60., 0xffb446, 0.45)
}
fn river(y: f32) -> Pt {
    let v = (y - 279.) / 321.;
    let axis = 847. - 451. * v + 62. * (8.5 * v + 3.99).sin() + 38. * v * v;
    (axis, 6. + 65. * v + 190. * v * v)
}

fn lamp(p: &mut Art, x: f32, y: f32, s: f32) {
    let f = Frame::new((x, y), s, 0.);
    f.line(p, (0., 0.), (0., -77.), 4.4, 0x191927, 1.);
    f.line(p, (0., -2.), (0., -21.), 7.1, 0x292332, 1.);
    f.poly(
        p,
        &[(-6., -68.), (6., -68.), (11., -94.), (-11., -94.)],
        0x292334,
    );
    f.poly(
        p,
        &[(-4., -72.), (4., -72.), (7., -92.), (-7., -92.)],
        0xffdc79,
    );
    f.line(p, (0., -70.), (0., -94.), 1.12, 0x513647, 1.);
    f.poly(p, &[(-14., -94.), (14., -94.), (0., -105.)], 0x1e1e2f);
    f.line(p, (-14., -95.), (1., -105.), 2.72, 0xf5eee5, 1.);
    f.spot(p, 0., -108., 2.81, 3.54, 0x252031, 1.);
    p.glow(x, y - 83. * s, 37. * s, 45. * s, 0xffb02c, 0.56);
    p.glow(x, y - 83. * s, 15. * s, 18. * s, 0xfff2ae, 0.7);
    p.glow(x, y, 71. * s, 14. * s, 0xffbc47, 0.37)
}

// The front and rear edges share the same crown and meet the path at
// both ends. Only the middle of the span is open to the stream.
const HALF_SPAN: f32 = 117.;
const SPRING: f32 = 0.695;
fn deck(xc: f32, u: f32, depth: f32) -> Pt {
    (
        xc + HALF_SPAN * u - 6. * depth,
        383. + 26. * u * u - 8. * u - 16. * depth,
    )
}
fn soffit(u: f32) -> f32 {
    396. + 36. * (u / SPRING).powi(2) - 8. * u
}

// The near rail is painted after the crossing figure. Snow rests on the
// top of the handrail and posts, leaving the gaps between them open.
fn balustrade(p: &mut Art, lens: &Lens, depth: f32, dusk: f32) {
    let (xc, _) = river(409.);
    let at = |u: f32, h: f32| {
        let (x, y) = deck(xc, u, depth);
        lens.screen(x, y - h)
    };
    let s = lens.zoom;
    let h = 21. - depth * 1.5;
    for i in -8..=8 {
        let u = i as f32 / 8.;
        let end = i == -8 || i == 8;
        let w = if end { 6. } else { 3.55 };
        let top = at(u, h + if end { 4. } else { 1. });
        p.line(at(u, -1.), top, w * s, 0x382634);
        p.stroke(
            shift(at(u, 1.), s, 0.),
            shift(top, s, 0.),
            s,
            0xbb7750,
            0.68,
        );
        if end {
            p.line(
                shift(top, -3. * s, 0.),
                shift(top, 3. * s, 0.),
                4. * s,
                0x3b2931,
            );
            p.egg(
                top.0,
                top.1 - 2. * s,
                5. * s,
                2.4 * s,
                0.,
                0xfff9ef,
                1. - 0.39 * dusk,
            );
        }
    }
    for i in -32..32 {
        let a = i as f32 / 32.;
        let b = (i + 1) as f32 / 32.;
        if depth > 0. {
            p.line(at(a, 0.), at(b, 0.), 3.8 * s, 0x44333b);
        }
        p.line(at(a, 7.), at(b, 7.), 2.2 * s, 0x432c32);
        p.line(at(a, h), at(b, h), 4.4 * s, 0x352331);
        p.stroke(
            at(a, h + 2.),
            at(b, h + 2.),
            (2. + rnd(i) * 0.63) * s,
            0xfef5e6,
            1. - 0.38 * dusk,
        );
    }
}

fn bridge(p: &mut Art) {
    let (xc, _) = river(409.);
    // The stonework ends inside the banks, covered by the same snow
    // berm that runs beside the lane. No exposed vertical end caps.
    p.area(xc - HALF_SPAN, 380., xc + HALF_SPAN, 448., |x, y, old| {
        let u = (x - xc) / HALF_SPAN;
        let edge = deck(xc, u, 0.).1;
        if y < edge || u.abs() > 1. {
            return old;
        }
        let vault = soffit(u);
        let apron = (u.abs() - SPRING) / (1. - SPRING);
        if apron < 0. && y > vault {
            return mul(old, lerp(0.39, 1., ease(vault, vault + 13., y)));
        }
        let toe = lerp(432. - 8. * u, edge + 0.6, apron.clamp(0., 1.));
        if y > toe {
            return old;
        }
        let band = (y + 0.068 * (x - xc)) / 6.;
        let brick = (x + band.floor() * 6.4) / 13.;
        let joint = band.fract() < 0.13 || brick.fract() < 0.063;
        let stone = grad(
            0x46394a,
            0x998075,
            0.72 * rnd(band.floor() as i32 * 69 + brick.floor() as i32),
        );
        let masonry = if joint { mul(stone, 0.59) } else { stone };
        let top = mul(masonry, 0.53 + 0.47 * ease(3., 11., y - edge));
        mix(top, old, ease(toe - 1.6, toe, y))
    });
    for i in -16..16 {
        let a = SPRING * i as f32 / 16.;
        let b = SPRING * (i + 1) as f32 / 16.;
        let rim = |u: f32, d: f32| (xc + HALF_SPAN * u + 9. * d * u, soffit(u) - 6. * d);
        let block = [0xa28a77, 0x88716a, 0x957c72, 0x75626a][(i + 16) as usize % 4];
        p.veil(&[rim(a, 0.), rim(a, 1.), rim(b, 1.), rim(b, 0.)], block, 1.);
        p.line(rim(a, 0.), rim(a, 1.), 0.86, 0x493543);
        p.line(rim(a, 0.), rim(b, 0.), 2.1, 0x32283a);
    }
    for side in [-1., 1.] {
        let (x, y) = deck(xc, side, 0.);
        // Low piles of drifted snow cover the outside of each footing.
        for j in 0..15 {
            let k = j as f32 / 14.;
            let px = x - side * k * 34.;
            let py = y + 2.4 + (17. + 2. * side) * k + 3. * k * k + 2.6 * rnd(j * 9 + side as i32);
            let size = 5. + rnd(j + 15) * 7.;
            p.egg(px, py + 4., size + 1., 5., -side * 0.24, 0x7d93b0, 0.84);
            p.egg(
                px + side * 2.,
                py,
                size * 1.6,
                3.5 + 2. * rnd(j),
                -side * 0.18,
                0xe6edf2,
                0.88,
            );
            p.egg(px, py - 2.6, size * 0.94, 2.7, -side * 0.23, 0xfffcf6, 0.84);
            p.glow(px + side * 9., py + 3., 25., 8., 0xe9eff5, 0.38);
        }
    }
    let at = |q, d| deck(xc, q, d);
    for i in -24..24 {
        let u = i as f32 / 24.;
        let v = (i + 1) as f32 / 24.;
        p.veil(&[at(u, 0.), at(u, 1.), at(v, 1.), at(v, 0.)], 0xd4c9bd, 1.);
        p.stroke(at(u, 0.), at(u, 1.), 0.88, 0x705349, 0.51);
        p.stroke(at(u, 0.57), at(v, 0.57), 10., 0xfff2d5, 0.48);
        p.line(at(u, 0.), at(v, 0.), 6., 0x4c3035);
        p.line(at(u, 0.1), at(v, 0.1), 2.6, 0xf7dfb3);
    }

    for side in [-1., 1.] {
        let (x, y) = deck(xc, side, 1.);
        lamp(
            p,
            x + side * 13.,
            y - 2.,
            if side > 0. { 0.83 } else { 0.77 },
        );
    }
}

// Low rose hips in the shelter of the left bank. On the exposed
// right bank a few reed heads bend together toward the stream.
fn winter_bank(p: &mut Art) {
    for (x, y, w, h, seed) in [
        (87., 566., 97., 54., 93),
        (198., 512., 23., 16., 31),
        (880., 489., 46., 26., 28),
    ] {
        for j in 0..(w / 8.) as i32 {
            let k = seed + 39 * j;
            let root = (x + w * (rnd(k) - 0.5), y + 9. * rnd(k + 16));
            let elbow = shift(
                root,
                15. * (rnd(k + 9) - 0.6),
                -h * (0.24 + 0.38 * rnd(k + 78)),
            );
            taper(
                p,
                root,
                shift(root, -8., -h * 0.19),
                elbow,
                2.,
                1.34,
                0x443345,
            );
            for u in 0..3 {
                let b = shift(
                    elbow,
                    (rnd(k * 31 + u) - 0.59) * w * 0.37,
                    -h * (0.13 + 0.46 * rnd(k - u)),
                );
                taper(p, elbow, shift(b, 4., 7.), b, 1.51, 0.6, 0x493442);
                if rnd(k + u) > 0.42 {
                    p.oval(b.0, b.1, 2.4, 1.9, 0x9d372b);
                    p.oval(b.0 - 1., b.1 - 1.6, 1.9, 1.1, 0xe3eaf3);
                }
            }
        }
        p.egg(x - 9., y + 6., w * 0.88, h * 0.12, -0.05, 0x6786a8, 0.41);
        p.egg(x, y + 3., w * 0.63, h * 0.15, -0.06, 0xf5f6f7, 0.91);
    }
    for i in 0..19 {
        let y = 506. + rnd(544 + i) * 93.;
        let (axis, r) = river(y);
        let x = axis + r + 24. + rnd(i) * 21.;
        let tip = shift((x, y), -7. - 28. * rnd(42 + i), -19. - 42. * rnd(717 + i));
        taper(p, (x, y), (x - 4., tip.1 + 3.), tip, 1.95, 0.62, 0x69505a);
        if i % 4 == 0 {
            let a = shift(tip, -5., -7.);
            p.stroke(tip, a, 3.8, 0x49364a, 0.93);
            p.oval(a.0, a.1, 2.64, 1.63, 0xe5eff8);
        }
        p.egg(x, y, 7., 2.77, 0.25, 0xe5eaf1, 0.9);
    }
}

fn lanes(p: &mut Art) {
    // Compressed snow along the lane and individual walks to the doors.
    for (a, b, d, w) in [
        ((174., 345.), (192., 367.), (229., 449.), 14.),
        ((292., 314.), (260., 357.), (293., 427.), 12.),
        ((477., 289.), (519., 330.), (522., 390.), 10.),
        ((701., 282.), (669., 321.), (604., 338.), 11.),
        ((604., 338.), (561., 355.), (537., 393.), 14.),
        ((833., 393.), (904., 392.), (1035., 325.), 20.),
        ((112., 556.), (277., 331.), (635., 406.), 35.),
    ] {
        for i in 1..=90 {
            let u = i as f32 / 90.;
            let mut q = quad(a, b, d, u);
            q.0 += 1.84 * (i as f32 * 0.186).sin();
            q.1 += 1.51 * (i as f32 * 0.24).sin();
            let r = w * (0.48 + 0.7 * u) * (0.98 + 0.06 * rnd(i));
            p.egg(q.0, q.1, r * 1.35, r * 0.55, -0.05, 0x7183a3, 0.13);
            p.egg(q.0, q.1 - 1., r * 1.18, r * 0.44, -0.05, 0xf3dfcc, 0.26);
        }
    }
    for j in 0..23 {
        let x = 43. * j as f32 + 3.;
        let y = 455. + 60. * (x * 0.012).cos() + 54. * rnd(j + 1);
        p.glow(x, y, 149., 9. + 16. * rnd(j), 0x637eaa, 0.33);
        p.glow(x, y - 12., 106., 14., 0xfff9eb, 0.66)
    }
}

pub(super) fn townscape(p: &mut Art) {
    p.area(0., 0., 1020., 327., |x, y, _| {
        let wash = noise(x * 0.006, y * 0.012)
            + 0.39 * noise(x * 0.031, y * 0.034)
            + 0.13 * noise(x * 0.089, y * 0.1);
        let sky = grad(0x5086b1, 0xfaf5e8, ease(-34., 171., y));
        mix(
            sky,
            c(0xfffaf0),
            0.37 * ease(0.32, 1.3, wash) + 0.27 * ease(307., 68., (x - 635.).abs()),
        )
    });
    ridge(p, 249., 197., 19.2, 0xa5bed5);
    ridge(p, 245., 156., 8.34, 0x6988a2);
    for j in 0..91 {
        let x = j as f32 * 12. - 14.;
        let h = 48. + 116. * rnd(j + 23);
        p.glow(x, 205. - h * 0.22, 46., h * 0.87, 0x364260, 0.51);
        fir(p, x, 247., h, j + 11, true)
    }
    p.glow(615., 92., 335., 247., 0xfff7dc, 0.48);
    soften(p, 2.45);
    p.area(0., 230., 1020., 600., |x, y, b| {
        let crest = 271. - 41. * noise(0.005 * x, 132.);
        let w = y * 0.073 + 0.72 * (x * 0.011).sin();
        let cloud = 0.47 * noise(0.008 * x, w * 0.66)
            + 0.24 * noise(0.025 * x, w * 0.97)
            + 0.29 * noise(x * 0.003, y * 0.009);
        let snow = grad(0x809cc2, 0xfff9ea, ease(0.16, 0.79, cloud));
        let path = ease(
            85.,
            9.,
            (y - 343. - 0.047 * x + 22. * (0.012 * x).cos()).abs(),
        );
        mix(
            b,
            mix(snow, c(0xffdeb4), 0.33 * path),
            ease(crest - 2., crest + 1., y),
        )
    });
    lanes(p);
    // Snow stream cut into the same landscape on which the village stands.
    p.area(0., 279., 1020., 600., |x, y, b| {
        let (a, r) = river(y);
        let side = (x - a).abs() - r;
        let z = side + 11. * (noise(x * 0.041, y * 0.116) - 0.5);
        let current = grad(0x1f314c, 0x728aa8, noise(x * 0.015, y * 0.16));
        if z < 0. {
            return current;
        }
        let bank = grad(0x233349, 0x614d52, noise(x * 0.091, y * 0.171));
        let edge = 4. + r * 0.078;
        let blue = mix(b, c(0x6481a3), 0.55 * ease(edge * 4., edge, z));
        let cap = mix(blue, c(0xfff8e9), ease(12., 0., (z - edge).abs()));
        mix(bank, cap, ease(edge * 0.88, edge, z))
    });
    for i in 0..188 {
        let v = rnd(i + 92);
        let y = 293. + v * 307.;
        let (a, r) = river(y);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let u = a + side * (r + (0.2 + rnd(i)) * r * 0.094);
        let size = (2.8 + 8. * v) * (0.35 + 1.09 * rnd(i + 91));
        let lean = 0.76 * (rnd(i + 12) - 0.5);
        let width = size * (0.78 + 0.93 * rnd(i + 34));
        p.egg(u, y, width, size * 0.72, lean, 0x423748, 0.93);
        p.egg(
            u,
            y - size * 0.41,
            width * 1.07,
            size * 0.53,
            lean,
            0xa9bfd9,
            0.97,
        );
        p.egg(
            u + size * 0.12,
            y - size * 0.62,
            width * 0.89,
            size * (0.31 + 0.34 * rnd(i + 345)),
            lean,
            0xf2f4f4,
            0.93,
        )
    }
    bare(p, 390., 251., 217., 41, 0x4c4150);
    bare(p, 821., 267., 193., 52, 0x5d5161);
    bare(p, 94., 283., 254., 19, 0x47374d);
    belfry(p, 619., 265.);
    fir(p, 638., 278., 47., 741, false);
    for home in ROW {
        home.paint(p);
    }
    fir(p, 22., 356., 221., 145, false);
    bare(p, 28., 368., 292., 94, 0x261f31);
    fir(p, 836., 286., 162., 568, false);
    fir(p, 942., 312., 219., 722, false);
    fir(p, 888., 321., 297., 76, false);
    fir(p, 1004., 335., 270., 216, false);
    for (x, y, h, id) in [
        (386., 352., 96., 49),
        (437., 364., 66., 28),
        (243., 390., 76., 107),
        (82., 440., 171., 40),
        (895., 354., 85., 109),
    ] {
        fir(p, x, y, h, id, false);
    }
    fir(p, 341., 396., 152., 143, false);

    fir(p, 393., 381., 73., 154, false);
    // A split rail borders the steepest bank. It stops before the
    // fork in the footpath, leaving a gap for the shop and church.
    let mut rail = None;
    for i in 0..11 {
        let u = i as f32 / 10.;
        let q = quad((208., 430.), (347., 387.), (461., 388.), u);
        let post = shift(q, 0., -23. - 3. * rnd(i + 22));
        p.egg(q.0 - 6., q.1, 10., 2.8, -0.13, 0x444564, 0.43);
        p.line(q, post, 4.2, 0x42343d);
        p.oval(post.0, post.1, 3.8, 2.4, 0xeef2f1);
        if let Some(b) = rail {
            for dy in [6., 16.] {
                p.line(shift(post, 0., dy), shift(b, 0., dy), 3.7, 0x53404a);
                p.line(
                    shift(post, 0., dy - 1.6),
                    shift(b, 0., dy - 1.6),
                    2.3,
                    0xf7f8e9,
                );
            }
        }
        rail = Some(post);
    }
    // A snow-topped fence following the bank, terminating at the bridge.
    let mut prev = None;
    for i in 0..9 {
        let u = i as f32 / 8.;
        let a = (lerp(781., 829., u), 302. + 59. * u - 19. * u * (1. - u));
        let h = 13. + 8. * u;
        let post = shift(a, 0., -h);
        p.egg(a.0 - 2., a.1 + 0.6, 6., 1.5, -0.14, 0x535f83, 0.44);
        p.line(a, post, 3.4, 0x4c3a45);
        p.egg(a.0, a.1, 3.8, 1.63, -0.07, 0xf5f2ea, 0.94);
        p.oval(post.0, post.1, 2.4, 1.7, 0xf9f8f2);
        if let Some(b) = prev {
            p.line(shift(post, 0., 4.), shift(b, 0., 4.), 2.6, 0x56434f);
            p.line(
                shift(post, 0., h * 0.73),
                shift(b, 0., (h - 1.) * 0.73),
                1.9,
                0x584451,
            );
            p.line(shift(post, 0., 2.), shift(b, 0., 2.), 1.56, 0xefeff4);
        }
        prev = Some(post)
    }
    lamp(p, 242., 355., 0.68);
    lamp(p, 557., 315., 0.58);
    bridge(p);
    for (x, y, h, id) in [
        (959., 530., 182., 551),
        (3., 519., 195., 612),
        (-36., 603., 260., 772),
        (846., 604., 138., 501),
    ] {
        fir(p, x, y, h, id, false)
    }
    winter_bank(p);
    // Footfalls indent the top layer; pairs fan out toward the bridge.
    for (a, b, d, count) in [
        ((176., 348.), (210., 410.), (229., 447.), 13),
        ((496., 295.), (519., 329.), (522., 390.), 12),
        ((222., 450.), (406., 363.), (588., 412.), 36),
    ] {
        for j in 0..count {
            let u = (j as f32 + 0.18 * rnd(j)) / count as f32;
            let (x, y) = quad(a, b, d, u);
            let dir = if j % 2 == 0 { 1. } else { -1. };
            let angle = (lerp(b.1 - a.1, d.1 - b.1, u)).atan2(lerp(b.0 - a.0, d.0 - b.0, u));
            let (x, y) = (x - 2.5 * dir * angle.sin(), y + dir * 1.8 * angle.cos());
            p.egg(x, y + 0.8, 2.4, 1.42, angle, 0xfff8dd, 0.85);
            p.egg(x, y, 2.43, 1.31, angle, 0x43517a, 0.61);
        }
    }
    // Dry pigment stays sharp on the timbers. Preserve the blue folds
    // in the snow instead of pushing the white paper into clipping.
    p.all(|x, y, b| {
        let wash = noise(x * 0.063, y * 0.076);
        let grain = noise(x * 0.68, y * 0.73);
        mul(b, 0.935 + 0.07 * grain + 0.038 * wash)
    });
}

// Distant flakes and the flakes drifting past the lens move in the same
// wind. Depth scales fall speed, defocus and size; there is no reset in view.
fn flakes(p: &mut Art, t: f32) {
    for j in 0..1278 {
        let d = rnd(j + 18).powi(3);
        let speed = 22. + d * 101. + 19. * rnd(j + 5487);
        let y = (710. * rnd(j + 6001) + t * speed).rem_euclid(710.) - 52.;
        let u = 1381. * rnd(j + 711);
        let phase = rnd(j + 614) * TAU + 0.021 * t * speed;
        let gust = 0.79 * (t * 1.14 + u * 0.002).sin() + 0.4 * (t * 1.62 + u * 0.004).cos();
        let x = (u + (6. + d * 18.) * phase.sin() + (15. + 26. * d) * gust - (8. + 22. * d) * t)
            .rem_euclid(1220.)
            - 88.;
        if x < -11. || x > 1031. || y < -9. || y > 609. {
            continue;
        }
        let r = 0.74 + 2.56 * d + rnd(j + 602) * 0.71;
        let angle = 0.26 + 0.29 * phase.cos();
        let light = (0.78 + 0.22 * (t * 2.7 + phase * 1.2).sin()) * (0.63 + 0.42 * d);
        if d > 0.84 {
            p.glow(x, y, r * 1.95, r * 2.27, 0xfffcf8, 0.65 * light)
        } else {
            p.egg(x, y, r * 0.79, r * 1.21, angle, 0xfffcf8, light)
        }
    }
}

struct Lens {
    center: Pt,
    zoom: f32,
}
impl Lens {
    fn at(t: f32) -> Self {
        // Track the bridge first, then let the windows and steeple enter the shot.
        let k = ease(-0.75, 12.6, t);
        let zoom = 1.96_f32.powf(1. - k);
        let margin = 1. - 1. / zoom;
        let pan = ease(-0.2, 8.9, t);
        let center = (
            510. + 282. * margin * (margin / 0.49).powf(1.55),
            300. + margin * lerp(117., -250., pan),
        );
        Self { center, zoom }
    }
    fn world(&self, x: f32, y: f32) -> Pt {
        (
            self.center.0 + (x - 510.) / self.zoom,
            self.center.1 + (y - 300.) / self.zoom,
        )
    }
    fn screen(&self, x: f32, y: f32) -> Pt {
        (
            510. + (x - self.center.0) * self.zoom,
            300. + (y - self.center.1) * self.zoom,
        )
    }
}

fn chimney_air(p: &mut Art, lens: &Lens, t: f32, house: houses::House) {
    let (u, v) = house.vent();
    let (a, b) = lens.screen(u, v);
    let sc = house.scale * lens.zoom;
    let id = house.style;
    for i in 0..56 {
        let v = (i as f32 + t * 9.).rem_euclid(56.) / 56.;
        let u = v * 2.7 - t * 1.1 + id as f32;
        let size = sc * (4. + 16. * v);
        let dx = sc * (-42. * v * v + v * (u * 1.77).sin() * 12.);
        let dy = sc * (-93. * v + 3. * v * u.sin());
        p.glow(
            a + dx,
            b + dy,
            size * 1.24,
            size,
            0xebedf7,
            0.12 * ease(1., 0.1, v) * ease(0., 0.1, v),
        )
    }
}

// The boots advance from the distance travelled along each lane. The
// loaded foot stays on the slope, while the other clears the snow.
fn pedestrian(
    p: &mut Art,
    lens: &Lens,
    pos: Pt,
    slope: f32,
    travel: f32,
    stature: f32,
    (coat, scarf): (u32, u32),
) {
    let dir = travel.signum();
    let stride = if dir < 0. { 11.7 } else { 14.2 } * stature;
    let gait = (travel.abs() / stride).fract();
    let lift = 0.51 * (gait * TAU).sin().powi(2);
    let s = stature * (0.86 + (pos.1 - 287.) * 0.0025);
    let scale = s * lens.zoom;
    let f = Frame::new(lens.screen(pos.0, pos.1), scale, 0.);
    f.spot(p, -6., 1., 12., 1.9, 0x454674, 0.18);
    f.spot(p, -3., 0.2, 8., 1.74, 0x29354a, 0.4);
    for side in [0., 0.5] {
        let q = (gait + side).fract();
        let swing = (q - 0.5).max(0.) * 2.;
        let dx = -dir * stride / s * (q - 0.25 - ease(0., 1., swing));
        let dy = -(swing * PI).sin() * 1.45;
        let foot = (dx, dy + slope * dx + side - 0.52);
        let knee = (
            dx * 0.48 + dir * (swing * PI).sin() * 1.35,
            -5.7 + 0.48 * foot.1,
        );
        f.line(p, (0., -12. - lift), knee, 2.61, 0x231e2a, 1.);
        f.line(p, knee, foot, 2.18, 0x231e2a, 1.);
        f.line(p, foot, shift(foot, dir * 1.72, 0.), 1.87, 0x201c2a, 1.);
    }
    let body = Frame::new(f.at(0., -lift), scale, dir * 0.052);
    body.shape(
        p,
        &[
            (-4., -10.),
            (-3.4, -21.),
            (-2., -24.),
            (2., -24.),
            (3.9, -21.),
            (4.6, -10.),
        ],
        coat,
    );
    body.spot(p, dir * 0.5, -26.6, 3.2, 3.78, 0x2a2330, 1.);
    body.line(p, (-2.1, -28.3), (-0.15, -29.4), 0.84, 0xffcb8d, 0.63);
    body.line(p, (-3., -23.), (2.7, -23.), 1.8, scarf, 0.93);
    body.line(
        p,
        (0., -21.),
        (dir * 3.1 * (gait * TAU).cos(), -13.),
        2.32,
        0x231e2b,
        0.65,
    );
    if stature < 0.92 {
        body.spot(p, 0., -28.3, 3.54, 2.65, scarf, 1.);
        body.spot(p, -dir * 0.95, -31.2, 1.35, 1.4, scarf, 1.);
    }
}

fn walkers(p: &mut Art, lens: &Lens, t: f32, dusk: f32) {
    let u = t / 13.;
    for (offset, phase, coat, h) in [(12., 6.1, 0x303042, 0.87), (0., 0., 0x762e37, 1.)] {
        let (x, y) = quad((694., 287.), (661., 322.), (606., 337.), u);
        let slope = -(35. - 20. * u) / (33. + 22. * u);
        pedestrian(
            p,
            lens,
            (x + offset, y - offset * 0.15),
            slope,
            x - 694. - phase - 0.01,
            h,
            (coat, 0xce8746),
        );
    }
    let (xc, _) = river(409.);
    balustrade(p, lens, 1., dusk);
    let k = lerp(-0.77, 0.78, u);
    pedestrian(
        p,
        lens,
        deck(xc, k, 0.54),
        (52. * k - 8.) / HALF_SPAN,
        HALF_SPAN * (k + 0.77),
        1.04,
        (0x203a46, 0xca5436),
    );
    balustrade(p, lens, 0., dusk);

    // A taller coat and a child follow the nearer curve at different strides.
    for (lead, h, coat, scarf) in [
        (0.064, 1.02, 0x513444, 0xe8a761),
        (0., 0.74, 0x994832, 0xe6bc79),
    ] {
        let v = 0.12 + 0.51 * u + lead;
        let (x, y) = quad((222., 458.), (406., 371.), (588., 420.), v);
        let slope = (-87. + 136. * v) / (184. - 2. * v);
        pedestrian(
            p,
            lens,
            (x, y + if lead == 0. { 4. } else { 0. }),
            slope,
            x - 222.,
            h,
            (coat, scarf),
        );
    }
}

pub(super) fn snowfall(p: &mut Art, base: &Art, t: f32) {
    let lens = Lens::at(t);
    let twilight = ease(1., 13., t);
    let (xc, _) = river(409.);
    p.all(|x, y, _| {
        let (u, v) = lens.world(x, y);
        let mut color = base.at(u, v);
        if v > 296. {
            let (axis, r) = river(v);
            let across = u - axis;
            let bank = ease(r - 1., r * 0.68, across.abs());
            let q = (u - xc) / HALF_SPAN;
            let rear = deck(xc, q, 1.).1;
            let clear = if v > 448. {
                1.
            } else {
                ease(rear - 2., rear - 9., v) * ease(385., 370., v)
                    + ease(soffit(q) + 2., soffit(q) + 16., v)
                        * ease(SPRING, SPRING - 0.032, q.abs())
                    + ease(433., 448., v) * (1. - ease(SPRING, SPRING - 0.032, q.abs()))
            };
            let visible = clear * bank * ease(298., 342., v);
            if visible > 0.001 {
                let reach = (v - 300.) / 300.;
                let wave = noise(u * 0.029, v * 0.21 - 1.6 * t) - 0.5;
                let ripple = noise(u * 0.108 + wave, v * 0.49 - t * 0.97) - 0.5;
                let bend = (wave * 32. + ripple * 13.) * (0.46 + reach);
                let shade = grad(0x10253e, 0x849fba, 0.42 + 0.93 * wave + 0.44 * ripple);
                let beam = |a: f32, w: f32| ease(w, 0., (u - a + bend).abs());
                let lamp = beam(xc - 110., 39.)
                    + 0.76 * beam(xc + 75., 36.)
                    + 0.62 * beam(495., 55.)
                    + 0.48 * beam(732., 23.);
                let gold = lamp * (0.46 + 0.76 * wave + 0.76 * ripple);
                let water = mix(shade, c(0xffaf3d), gold * (1. + 0.5 * twilight));
                let shine = lamp * ease(0.08, 0.51, ripple + 0.66 * wave);
                color = mix(color, mix(water, c(0xffefb5), shine), visible)
            }
        }
        // Last sunlight runs over the roof slopes. Amber interiors
        // outlast the blue dusk outside; keep the window tracery dark.
        let amber = ease(0.16, 0.47, color[0] - color[2]) * ease(0.44, 0.92, color[0]);
        let indoor = (u * 0.0012).clamp(0., 1.);
        let local = ease(1. + indoor * 4., 4. + indoor * 4., t);
        let cool = [
            color[0] * 0.49 + 0.021,
            color[1] * 0.61 + 0.029,
            color[2] * 0.81 + 0.07,
        ];
        let dusk = mix(color, cool, twilight);
        let shaft = ease(334., 0., (u + v * 0.65 - 87. - 141. * t).abs()) * ease(9., 3., t);
        let snow = ease(0.46, 0.94, color[2]);
        let sun = mix(dusk, c(0xffe6af), shaft * (0.13 + 0.29 * snow));
        let glass = mix(mul(color, 0.74), mul(color, 1.08), local);
        mix(sun, glass, amber)
    });
    for (x, y, w, delay) in [
        (171., 277., 73., 1.),
        (303., 269., 54., 2.8),
        (495., 250., 56., 4.5),
        (619., 163., 39., 5.),
        (701., 226., 51., 6.5),
        (772., 234., 32., 7.),
    ] {
        let (a, b) = lens.screen(x, y);
        let r = w * lens.zoom;
        p.glow(
            a,
            b,
            r,
            r * 0.67,
            0xff9637,
            0.16 * ease(delay, delay + 2., t),
        );
    }
    // Lanterns spill on the snow, without painting over the dark
    // trunks and bridge supports that interrupt the pools of light.
    for (x, y, w) in [
        (242., 355., 63.),
        (557., 315., 48.),
        (xc + HALF_SPAN + 7., 383., 82.),
        (xc - HALF_SPAN - 19., 399., 66.),
        (178., 345., 51.),
        (306., 316., 36.),
        (495., 295., 41.),
    ] {
        let (a, b) = lens.screen(x, y);
        let r = w * lens.zoom;
        p.area(a - r, b - r * 0.34, a + r, b + r * 0.34, |u, v, col| {
            let d = ((u - a) / r).powi(2) + ((v - b) / (r * 0.34)).powi(2);
            let k = ease(0.26, 0.76, col[2]) * ease(1., 0., d);
            mix(col, c(0xffcc75), k * (0.14 + 0.52 * twilight))
        });
    }
    for house in ROW {
        chimney_air(p, &lens, t, house);
        house.occupant(p, &lens, t);
    }
    walkers(p, &lens, t, twilight);
    flakes(p, t);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_landings_stay_on_dry_ground_and_in_the_shot() {
        let (xc, _) = river(409.);
        for side in [-1., 1.] {
            for depth in [0., 1.] {
                let (x, y) = deck(xc, side, depth);
                let (axis, r) = river(y);
                assert!((x - axis) * side > r + 15.);
                for i in 0..=312 {
                    let lens = Lens::at(i as f32 / 24.);
                    let (u, v) = lens.screen(x, y);
                    assert!((12.0..1008.0).contains(&u) && (0.0..600.0).contains(&v));
                }
            }
        }
        assert!(Lens::at(0.).zoom > 1.8);
    }

    #[test]
    fn smoke_and_lights_follow_the_painted_village_during_the_pullback() {
        let mut last = 2.;
        for i in 0..=312 {
            let lens = Lens::at(i as f32 / 24.);
            assert!(lens.zoom <= last);
            last = lens.zoom;
            for x in [0., 1020.] {
                for y in [0., 600.] {
                    let (u, v) = lens.world(x, y);
                    assert!((-0.001..=1020.001).contains(&u) && (-0.001..=600.001).contains(&v));
                }
            }
            for q in [(173., 335.), (619., 163.), (619., 409.)] {
                let (x, y) = lens.screen(q.0, q.1);
                assert!(len(delta(lens.world(x, y), q)) < 0.001)
            }
        }
    }
}
