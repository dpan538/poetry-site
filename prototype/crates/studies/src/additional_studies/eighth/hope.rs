use super::*;
pub(super) fn day(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x619ba0, 0xffe6af);
    p.glow(615., 207., 500., 363., 0xfffbdc, 0.97);
    for i in 0..106 {
        let x = rnd(i) * 1020.;
        let y = hash(i, 6) * 470.;
        p.glow(
            x,
            y,
            45. + rnd(i) * 76.,
            51.,
            if i % 3 == 0 { 0x9cba7a } else { 0xfff7ce },
            0.22,
        )
    }
    p.fade(0., 467., 1020., 133., 0xb5866a, 0x552f38);
    for y in [473., 489., 529., 581.] {
        p.rect(0., y, 1020., 2., 0x5b3931);
        p.boxa(0., y + 2., 1020., 1.5, 0xffd49f, 0.65)
    }
    p.area(0., 480., 1020., 600., |x, y, b| {
        mul(b, 0.91 + 0.19 * noise(x * 0.007, y * 0.55))
    });
    grain(p, 0.11)
}
// Two overlapping whorls of fluted outer petals and a smaller folded crown.
fn bud(p: &mut Art, x: f32, y: f32, t: f32) {
    let centre = (x, y);
    let angle = 0.022 * (t * 1.27).sin();
    for (row, count, len, w) in [(0, 13, 91., 24.), (1, 11, 69., 23.), (2, 9, 47., 18.)] {
        for j in 0..count {
            let id = row * 35 + j;
            let a = (j as f32 + 0.32 * row as f32) * TAU / count as f32
                + angle
                + 0.17 * (rnd(id) - 0.5);
            let r = len * (0.81 + 0.24 * hash(id, 61));
            let (s, k) = a.sin_cos();
            let u = x + k * r * 0.49;
            let v = y + s * r * 0.47;
            let bend = 13. * (hash(id, 7) - 0.46);
            let tint = hash(id, 1);
            let shadow = grad(0x651434, 0x97263c, tint);
            let light = grad(0xfa3c4d, 0xff986a, tint);
            let b = r * 0.54 + w * 0.43;
            p.area(u - b, v - b, u + b, v + b, |m, n, bg| {
                let dx = m - centre.0;
                let dy = (n - centre.1) * 1.06;
                let h = (dx * k + dy * s) / r;
                if h <= 0. || h > 1.035 {
                    return bg;
                }
                let side = (dy * k - dx * s - bend * h * h) / w;
                let z = h + 0.05 * side * side + 0.015 * (side * 8. + a).cos()
                    - 0.016 * (side * 18.).cos();
                let width = (0.22 + 0.78 * ease(0., 0.77, h)) * ease(1.09, 0.86, z).sqrt();
                if side.abs() > width || z > 1. {
                    return bg;
                }
                let edge = ease(0.87, 1., z) + 0.45 * ease(0.62, 1., side.abs() / width.max(0.01));
                let veins = (side * 23. + h * 3. + id as f32).sin();
                let ridge =
                    0.13 * (side * 6. + a).sin() + 0.055 * veins + 0.042 * hash(m as i32, n as i32);
                let color = mix(
                    shadow,
                    light,
                    0.12 + 0.74 * h + ridge - 0.14 * s - 0.21 * side.abs(),
                );
                mix(color, c(0xffc28b), 0.52 * edge * (0.44 + 0.56 * h))
            });
        }
    }
    p.egg(x, y, 20., 18., 0., 0x64102e, 0.92);
    for j in 0..106 {
        let r = 19. * (j as f32 / 106.).sqrt();
        let a = j as f32 * 2.39996;
        let (u, v) = rot(x, y, r, a);
        p.stroke(rot(x, y, r * 0.75, a), (u, v), 1.25, 0xf39338, 0.87);
        p.egg(
            u,
            v - 1.,
            1.4,
            2.,
            a,
            if j % 3 == 0 { 0xffed96 } else { 0xd47e22 },
            1.,
        )
    }
}
// A single contour from forearm to thumb, around each fingertip and back to the cuff.
// The glass scatters the shadow more where the wrist is held away from it.
fn hand_shadow(p: &mut Art, t: f32) {
    let rise = ease(9.05, 12.85, t);
    if rise <= 0. {
        return;
    }
    let contact = ease(11.45, 13.55, t);
    let x = 724. - rise * 63. - ease(13., 15., t) * 6.;
    let y = 590. - rise * 328. + ease(13.45, 15., t) * 5.;
    let outline: [Pt; 67] = [
        (15., 255.),
        (8., 184.),
        (2., 130.),
        (-8., 78.),
        (-14., 59.),
        (-28., 39.),
        (-48., 23.),
        (-61., 4.),
        (-73., -9.),
        (-83., -16.),
        (-88., -23.),
        (-86., -28.),
        (-79., -31.),
        (-69., -29.),
        (-57., -21.),
        (-46., -10.),
        (-38., -9.),
        (-35., -15.),
        (-38., -42.),
        (-46., -80.),
        (-48., -100.),
        (-46., -110.),
        (-41., -113.),
        (-36., -111.),
        (-32., -106.),
        (-27., -87.),
        (-18., -50.),
        (-15., -43.),
        (-11., -44.),
        (-11., -66.),
        (-13., -104.),
        (-12., -121.),
        (-9., -130.),
        (-4., -133.),
        (2., -131.),
        (6., -123.),
        (8., -89.),
        (8., -54.),
        (11., -44.),
        (14., -45.),
        (18., -76.),
        (23., -104.),
        (27., -112.),
        (32., -115.),
        (37., -114.),
        (41., -108.),
        (41., -99.),
        (37., -70.),
        (33., -37.),
        (35., -31.),
        (39., -32.),
        (50., -58.),
        (59., -73.),
        (64., -75.),
        (69., -72.),
        (70., -66.),
        (66., -54.),
        (55., -21.),
        (48., -4.),
        (43., 23.),
        (36., 48.),
        (35., 61.),
        (41., 86.),
        (58., 139.),
        (80., 203.),
        (99., 249.),
        (101., 255.),
    ];
    let mut pts = [(0., 0.); 67];
    // Integrate over the penumbra, clipping at the window, not the bottom of the canvas.
    for j in 0..21 {
        let (du, dv) = rot(0., 0., (j as f32 / 21.).sqrt(), j as f32 * 2.4);
        for (pt, (u, v)) in pts.iter_mut().zip(outline) {
            let spread = ease(20., -100., v);
            let blur = 15. - contact * (6. + 5.4 * spread);
            let dx = u * (1. - spread * 0.23 * (1. - contact)) + 0.095 * v + du * blur;
            let dy = v + spread * (1. - contact) * 21. + dv * blur;
            *pt = (x + dx, (y + dy).min(463.));
        }
        p.veil(
            &pts,
            0x101a2d,
            (0.029 + 0.019 * contact) * ease(9.25, 10.96, t),
        );
    }
}
pub(super) fn dusk(p: &mut Art, base: &Art, t: f32) {
    let q = ease(0.5, 8.95, t);
    let shut = ease(9.8, 14.4, t);
    let sun = 712. - q * 180.;
    p.glow(sun, 189., 286., 290., 0xffedb2, 0.47);
    for (i, (x, y, r)) in [(125., 209., 48.), (794., 224., 53.), (948., 177., 45.)]
        .into_iter()
        .enumerate()
    {
        let a = ease(4., 10., t);
        let u = x + if i == 1 {
            -35. * a
        } else {
            12. * (t * 0.3 + i as f32).sin()
        };
        let s = r + if i == 1 { 16. * a } else { 0. };
        let v = y - 1.6 * (s - r);
        p.glow(u, v + s * 1.17, s * 0.95, s * 1.67, 0x203746, 0.76);
        p.glow(u, v + s * 2.39, s * 2.46, s * 1.64, 0x203746, 0.80);
        p.glow(u, v, s * 1.51, s * 1.87, 0x203746, 0.79);
        p.glow(u, v + 2., s * 1.11, s * 1.44, 0x25313c, 0.59);
        p.glow(u, v + s * 4.19, s * 3.1, s * 4.24, 0x263646, 0.89);
        p.glow(u, v + s * 3.78, s * 2.69, s * 2.61, 0x213744, 0.68)
    }

    p.area(0., 0., 1020., 467., |_, y, b| {
        let a = ease(9.8, 13.3, t - 1.03 * y / 467.);
        let k = y.rem_euclid(39.);
        let f = ease(2., -1., k - 3. - a * 37.);
        let col = grad(0x344953, 0x869591, k / 42.);
        mix(mul(b, 1. - shut * 0.35), col, f * (0.25 + 0.64 * a))
    });
    hand_shadow(p, t);
    // Silhouettes belong to the glazing. The opaque wood catches its own light.
    p.area(0., 467., 1020., 600., |x, y, _| base.at(x, y));
    p.fade(0., 463., 1020., 19., 0xc49b7b, 0x684338);
    for x in [9., 982.] {
        p.rect(x, 0., 30., 467., 0x342f37);
        p.rect(x + 3., 0., 4., 467., 0xb89875)
    }
    p.boxa(0., 463., 1020., 137., 0x141526, 0.58 * shut);
    p.egg(301., 528., 154., 17., -0.045, 0x281526, 0.54);
    p.glow(377., 524., 93., 18., 0xffda83, 0.49 * (1. - shut));
    let u = 309. + 4. * (t * 1.27).sin();
    p.curve((355., 506.), (388., 304.), (u, 194.), 7., 0x2a5531);
    p.curve((352., 506.), (385., 304.), (u - 2., 194.), 1.8, 0x99ac54);
    leaf(p, (347., 300.), 105., 25., -2.67, 0x477834, 0x214839);
    leaf(p, (354., 328.), 88., 20., -0.67, 0x7f9d41, 0x275838);
    p.area(281., 345., 414., 533., |x, y, b| {
        let w = 30. + 31. * ease(382., 415., y) - 4. * ease(501., 533., y);
        let d = (x - 347.) / w;
        if d.abs() > 1. || y > 516. + 14. * (1. - d * d).sqrt() {
            return b;
        }
        let l = 0.39 * ease(0.08, 0., (d + 0.78).abs())
            + 0.6 * ease(0.042, 0., (d - 0.85).abs())
            + 0.36 * ease(0.089, 0., (d + 0.97).abs());
        let water = ease(430., 434., y);
        let z = mix(
            b,
            grad(0x193b40, 0x72ada0, water),
            0.28 + 0.32 * water + 0.22 * d.abs(),
        );
        mix(z, c(0xf8ffdf), l + 0.23 * ease(0.02, 0., (d - 0.98).abs()))
    });
    p.arc(347., 345., 33., 7., 0., TAU, 4., 0xdfe9c7);
    p.arc(347., 431., 60., 9., 0., TAU, 2., 0x9dcdc4);
    p.arc(347., 516., 56., 10., 0., PI, 4., 0xabc8b6);
    path(
        p,
        &[
            (289., 454.),
            (319., 463.),
            (335., 448.),
            (348., 450.),
            (375., 411.),
            (373., 396.),
        ],
        1.6,
        0xe3f4db,
        0.91,
    );
    path(
        p,
        &[(319., 463.), (330., 483.), (322., 499.)],
        1.6,
        0x16353b,
        0.85,
    );
    bud(p, u, 195., t);
    p.glow(334., 302., 235., 335., 0x191727, 0.16 * shut);
}
