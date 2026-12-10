use super::ink::*;
pub(super) fn snow(p: &mut Art) {
    p.all(|x, y, _| {
        let d = x + 0.6 * y + 60. * noise(x * 0.004, y * 0.007);
        mul(
            grad(
                0xa3c9e8,
                0xfffcf4,
                0.32 + 0.65 * ease(130., 540., d) - 0.54 * ease(1090., 1270., d),
            ),
            0.982 + 0.035 * hash(x as i32, y as i32),
        )
    });
}
fn print(p: &mut Art, x: f32, y: f32, r: f32, a: f32, depth: f32) {
    for off in [-1., 1.] {
        let (u, v) = rot(x, y, off * r * 0.73, a + PI / 2.);
        p.egg(u, v, r * 1.4, r * 0.65, a, 0xacc5de, depth * 0.34);
        for ang in [-0.76, 0., 0.76, PI] {
            let (l, h) = rot(u, v, if ang == PI { r * 0.64 } else { r * 1.4 }, a + ang);
            p.stroke(
                (u + 1., v + 2.),
                (l + 1., h + 2.),
                r * 0.32,
                0xffffff,
                depth,
            );
            p.stroke((u, v), (l, h), r * 0.27, 0x386093, depth);
        }
    }
}
const PATH: [Pt; 9] = [
    (215., 418.),
    (307., 370.),
    (401., 384.),
    (478., 309.),
    (552., 276.),
    (630., 301.),
    (708., 266.),
    (771., 214.),
    (852., 191.),
];
pub(super) fn hops(p: &mut Art, t: f32) {
    let zoom = 1.48 - 0.69 * ease(6., 12., t);
    let pan = 317. + 258. * ease(1., 9., t);
    let map = |(x, y): Pt| (510. + (x - pan) * zoom, 300. + (y - 311.) * zoom);
    for i in 0..1100 {
        let (x, y) = map((rnd(i) * 1450. - 130., rnd(i + 4812) * 800. - 100.));

        p.egg(
            x,
            y,
            1.8,
            0.9,
            -0.45,
            if i % 3 == 0 { 0x699ec9 } else { 0xffffff },
            0.36,
        )
    }
    // A broad penumbra beyond the path, without hard branch tips in the snow.
    for (x, y, w, h) in [
        (-80., 65., 325., 138.),
        (1098., 658., 297., 170.),
        (1130., -80., 314., 177.),
    ] {
        let (u, v) = map((x, y));
        p.glow(u, v, w * zoom, h * zoom, 0x7299c1, 0.18);
    }
    let cover = ease(9., 14., t);
    let step = (t - 0.96).max(0.) / 0.96;
    let idx = (step as usize).min(8);
    let u = ease(0.53, 0.98, step.fract());
    for i in 0..23 {
        let x = 35. + i as f32 * 49.;
        let y = 148. + (i as f32 * 0.35).sin() * 60.;
        let q = map((x, y));
        print(
            p,
            q.0,
            q.1,
            7.3 * zoom,
            0.42 * (i as f32 * 0.35).cos(),
            0.68 * (1. - cover) * ease(1., 6., t),
        );
    }
    for (j, &pt) in PATH.iter().enumerate() {
        if t < 0.96 + j as f32 * 0.96 {
            break;
        }
        let (x, y) = map(pt);
        print(
            p,
            x,
            y,
            10.5 * zoom,
            -0.45 + 0.32 * (j as f32 * 2.).sin(),
            1. - cover * 0.82,
        )
    }
    let heading = |j: usize| -0.45 + 0.32 * (j as f32 * 2.).sin();
    let angle = lerp(heading(idx), heading((idx + 1).min(8)), u);
    let pt = PATH[idx];
    let next = PATH[(idx + 1).min(8)];
    let q = map((lerp(pt.0, next.0, u), lerp(pt.1, next.1, u)));
    let flight = ease(8.99, 10.46, t);
    let land = 1. - ease(0., 0.96, t);
    let x = q.0 - 182. * land + 357. * flight;
    let y = q.1 - 248. * land - 376. * flight - if idx < 8 { (u * PI).sin() * 43. } else { 0. };
    let s = zoom;
    let flap = flight + land;
    p.egg(
        x + 28. + flap * 64.,
        q.1 + 10.,
        82. * s,
        24. * s,
        -0.28,
        0x5076a1,
        (0.25 - 0.18 * flap).max(0.),
    );
    if t < 10.5 {
        // Place each foot and all four toes with the exact transform used for the print.
        for sign in [-1., 1.] {
            let foot = rot(x, y, sign * 10.5 * s * 0.73, angle + PI / 2.);
            p.line(
                (x + sign * 7. * s - 6., y - 26. * s),
                foot,
                3.4 * s,
                0x864531,
            );
            for d in [-0.76, 0., 0.76, PI] {
                let tip = rot(
                    foot.0,
                    foot.1,
                    10.5 * s * if d == PI { 0.64 } else { 1.4 },
                    angle + d,
                );
                p.line(foot, tip, 2.1 * s, 0x9c5030);
            }
        }
        let bob = 4. * s * (t * 6.4).sin();
        let y = y - 42. * s + bob;
        for (i, col) in [0x182b48, 0x29466c, 0x456482].into_iter().enumerate() {
            let v = i as f32;
            p.egg(
                x - 66. * s,
                y + (11. + v * 6.) * s,
                48. * s,
                7. * s,
                -0.38 + v * 0.035,
                col,
                1.,
            )
        }
        p.egg(x, y, 57. * s, 38. * s, -0.35, 0x2a4664, 1.);
        p.egg(
            x + 14. * s,
            y + 4. * s,
            43. * s,
            30. * s,
            -0.35,
            0xf5c98d,
            1.,
        );
        p.egg(
            x + 26. * s,
            y - 5. * s,
            31. * s,
            28. * s,
            -0.22,
            0xde6934,
            1.,
        );
        let nod = 10. * (t * 3.).sin().max(0.).powi(5);
        let h = x + 36. * s;
        let b = y + (-31. + nod) * s;
        p.oval(h, b, 31. * s, 30. * s, 0x182c48);
        p.egg(h + 6. * s, b + 7. * s, 22. * s, 14. * s, -0.3, 0xf8e3cc, 1.);
        p.poly(
            &[
                (h + 25. * s, b - 3. * s),
                (h + 52. * s, b + 2. * s),
                (h + 27. * s, b + 8. * s),
            ],
            0x502e29,
        );
        p.oval(h + 13. * s, b - 4. * s, 6. * s, 6. * s, 0x080e21);
        p.oval(h + 15. * s, b - 6. * s, 2. * s, 2. * s, 0xffffff);
        let wing = ease(0., 0.2, flap) * (0.85 + 0.55 * (t * 23.).sin());
        for j in 0..6 {
            let m = j as f32;
            let a = 2.74 + m * 0.09 + wing;
            let end = rot(x - 5. * s, y - 11. * s, (64. - m * 4. + wing * 26.) * s, a);
            p.line(
                (x - 5. * s, y - 11. * s),
                end,
                (17. - m) * s,
                [0x172b43, 0x284362, 0x426580, 0x527b93, 0x608ca8, 0x284969][j],
            );
        }
        p.egg(
            x - 15. * s,
            y - 12. * s,
            27. * s,
            16. * s,
            -0.4 + wing,
            0x27405f,
            1.,
        );
        p.egg(
            x - 23. * s,
            y - 7. * s,
            19. * s,
            3. * s,
            -0.43 + wing,
            0xf1dfba,
            0.94,
        );
    }
    for i in 0..260 {
        let x = (rnd(i) * 1100. + t * (7. + rnd(i - 43) * 13.) + 13. * (t + i as f32).sin())
            .rem_euclid(1100.)
            - 40.;
        let y = (rnd(i + 633) * 640. + t * (19. + rnd(i) * 41.)).rem_euclid(640.) - 20.;
        p.egg(
            x,
            y,
            1. + rnd(i + 12) * 3.,
            2.5,
            0.,
            0xffffff,
            0.36 + 0.6 * cover,
        )
    }
    p.all(|x, y, b| {
        mul(
            b,
            1. - 0.49
                * ease(
                    0.62,
                    1.7,
                    ((x - 510.) / 540.).powi(2) + ((y - 300.) / 345.).powi(2),
                ),
        )
    });
}
