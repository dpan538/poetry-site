use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::Painting;
use super::camera::{Camera, Vec3};

const FOCUS: Vec3 = [0., 0.456, 3.8];

fn lens(t: f32) -> Camera {
    let move_back = smooth(4.0, 9.17, t);
    let approach = smooth(0., 4., t);
    let distance = 1.56 + 9.62 * move_back + 12.35 * (1. - approach);
    // The camera backs along its optical axis. Focal length stays
    // proportional to the cat's distance, holding its projected scale.
    Camera::new(
        [0., FOCUS[1] + 0.050 * distance, FOCUS[2] - distance],
        FOCUS,
        (0.103 + 0.815 * approach) * distance,
    )
}

fn bokeh(p: &mut Painting, cam: Camera, at: Vec3, t: f32, color: u32, intensity: f32) {
    if at[2] <= cam.eye[2] + 0.30 {
        return;
    }
    let focus = cam.scale(FOCUS);
    let scale = cam.scale(at);
    let blur = 0.005 + 0.132 * (scale - focus).abs();
    let at = cam.point(at);
    if at[0] < -0.3 || at[0] > 1.30 || at[1] < -0.30 || at[1] > 1.30 {
        return;
    }
    p.glow(
        at,
        [blur * 1.58 / 1.7, blur * 1.53],
        color,
        0.35 * intensity,
    );
    let [x, y] = at;
    let (sn, cs) = (t * 0.004 - 0.133).sin_cos();
    let r = blur * 0.924;
    let aa = 0.86 / p.cols as f32;
    p.fill(
        [x - blur / 1.7, y - blur, x + blur / 1.7, y + blur],
        color,
        |[u, v]| {
            let (a, b) = ((u - x) * 1.7, v - y);
            let i = (a * cs - b * sn).abs();
            let j = (a * sn + b * cs).abs();
            let d = i.max(j).max((i + j) * std::f32::consts::FRAC_1_SQRT_2);
            0.19 * intensity * (1. - smooth(r - aa, r + aa, d))
        },
    );
    p.glow(
        [at[0] - 0.23 * blur, at[1] - 0.19 * blur],
        [blur / 1.7, blur],
        color,
        0.44 * intensity,
    );
}

fn lane(p: &mut Painting, cam: Camera, t: f32) {
    p.wash(|uv, _| {
        if let Some(([x, _, z], _)) = cam.plane(uv, 1, 0.) {
            let wet = noise(x * 4.2, z * 2.9) * 0.27;
            let across = smooth(
                0.004,
                0.053,
                (x * 2.29 + (z * 3.).floor() * 0.5).rem_euclid(1.),
            );
            let seam = smooth(0.006, 0.107, (z * 3.).rem_euclid(1.)) * across;
            let near = 1. - smooth(0.35, 3.95, (z - 3.85).abs());
            let reflected = (1. - smooth(0.1, 2.38, (x - 1.11).abs())) * smooth(2.5, 16., z);
            let reflected2 = (1. - smooth(0.05, 1.31, (x + 0.75).abs())) * smooth(5., 21., z);
            let base = mix(
                tint(0x111B2B),
                tint(0x374458),
                0.38 + wet + 0.21 * (seam * near),
            );
            return mix(
                mix(base, tint(0xA57269), reflected * (0.39 + wet)),
                tint(0x58959B),
                reflected2 * (0.29 + wet),
            );
        }
        let edge = 1. - smooth(0.15, 0.63, (uv[0] - 0.50).abs());
        mix(tint(0x0D1424), tint(0x4C5561), edge * 0.65)
    });
    // A continuous kerb and shop fronts anchor the far view. The camera
    // stays in the lane, and every window shares its facade's depth.
    for side in [-1., 1.] {
        let q = |z: f32, y: f32| [side * 2.73, y, z];
        cam.polygon(
            p,
            [q(-12., 0.), q(37., 0.), q(37., 6.), q(-12., 6.)],
            if side < 0. { 0x1C283B } else { 0x302438 },
        );
        cam.line(p, q(-12., 0.082), q(32., 0.082), 0.038, 0x667581);
        for j in (-4..14).rev() {
            let z = j as f32 * 2.73 - 2.;
            let glass = if side < 0. { 0x35586A } else { 0x694251 };
            cam.polygon(
                p,
                [q(z, 0.23), q(z + 2.24, 0.23), q(z + 2.24, 2.4), q(z, 2.4)],
                glass,
            );
            cam.line(
                p,
                q(z, 2.41),
                q(z + 2.23, 2.41),
                0.044,
                if side < 0. { 0x78CCC9 } else { 0xEC856A },
            );
            for i in 1..4 {
                let x = z + 0.56 * i as f32;
                cam.line(p, q(x, 0.25), q(x, 2.40), 0.034, 0x232B3B);
            }
        }
    }
    for i in (0..8).rev() {
        let z = 10. + i as f32 * 2.28;
        let x = 2.4 + i as f32 * 0.28;
        cam.plate(
            p,
            -x - 1.0,
            0.,
            z,
            0.71,
            2.58,
            [0x343B4B, 0x354A54, 0x493E4B][i % 3],
        );
        cam.plate(
            p,
            x,
            0.03,
            z,
            0.84,
            2.61,
            [0x493F4D, 0x3D4951, 0x514550][i % 3],
        );
        cam.plate(p, -x - 0.88, 0.83, z - 0.019, 0.46, 0.82, 0x536770);
        cam.plate(p, x + 0.17, 0.72, z - 0.018, 0.51, 0.99, 0x79606A);
    }
    // Pendants sit just inside the two runs of glass. Their images
    // spread across the wide shot, then leave the frame with the dolly.
    for side in [-1., 1.] {
        for j in (0..17).rev() {
            let seed = if side < 0. { 31 } else { 73 };
            let z = -6.38 + j as f32 * 0.89 + 0.46 * hash(j, seed);
            if z <= cam.eye[2] + 0.72 {
                continue;
            }
            let x = side * (2.58 - 0.23 * hash(j, seed + 1));
            let ink = if side < 0. {
                [0x84E2D9, 0xB6CEFF, 0xFFBD86]
            } else {
                [0xFFAB78, 0xF48CA2, 0xFFDBA8]
            };
            let color = ink[j as usize % 3];
            let y = 1.48 + 0.73 * hash(j, seed + 2);
            let point = [x, y, z];
            let at = cam.point(point);
            if !(-0.2..1.2).contains(&at[0]) {
                continue;
            }
            let k = cam.scale(point);
            let intensity = 0.76 + 0.33 * hash(j, seed + 3);
            p.glow(at, [0.37 * k, 0.61 * k], color, 0.32 * intensity);
            bokeh(p, cam, point, t, color, 1.28 * intensity);
            if j % 3 != 1 {
                bokeh(
                    p,
                    cam,
                    [x, 0.62 + 0.46 * hash(j, seed + 4), z + 0.27],
                    t,
                    ink[(j as usize + 1) % 3],
                    0.87,
                );
            }
            // Broken vertical trails below each source, stretched toward the lens.
            let reflected = cam.point([x * 0.86, 0.012, z]);
            p.glow(reflected, [0.23 * k, 0.63 * k], color, 0.27 * intensity);
            for i in 0..5 {
                let v = hash(i + seed, j);
                let spot = cam.point([x * (0.78 + 0.09 * v), 0.009, z - 0.15 * i as f32]);
                p.glow(
                    spot,
                    [(0.10 + v * 0.21) * k, 0.034 * k],
                    color,
                    0.19 * intensity,
                );
            }
        }
    }
    for i in (0..82).rev() {
        let [z, x, y] = [
            6.1 + hash(i, 10) * 24.,
            (hash(i, 12) - 0.50) * 6.8,
            0.24 + 1.92 * hash(i, 15),
        ];
        let ink = [0xF5AE7A, 0xE08091, 0x82C4C4, 0xAB9ED9, 0xF3CCAA][i as usize % 5];
        let intensity = 0.32 + 0.86 * hash(i, 18);
        bokeh(p, cam, [x, y, z], t, ink, intensity);
        if i % 2 == 0 {
            let xy = cam.point([x, 0.015, z - 0.80]);
            let s = cam.scale([x, 0., z]);
            p.glow(xy, [0.44 * s / 1.7, 1.38 * s], ink, 0.31 * intensity);
        }
    }
}

fn cat(p: &mut Painting, cam: Camera, t: f32) {
    let z = FOCUS[2];
    let place = |x: f32, y: f32| cam.point([x, y, z]);
    let size = cam.scale(FOCUS) / 0.846;
    let at = place(0., 0.);
    p.glow(at, [0.28 * size, 0.050 * size], 0x09131F, 0.92);
    let sweep = |a: f32| {
        let wind = (t * 2.7).sin();
        place(
            -0.14 - 0.68 * a + 0.11 * a.powi(5) + 0.019 * wind * a.powi(3),
            0.050 + 0.067 * (1. - a).powi(3) + 0.128 * a.powi(6) + 0.028 * wind * a.powi(3),
        )
    };
    for i in 0..36 {
        let u = i as f32 / 36.;
        p.line(
            sweep(u),
            sweep(u + 1. / 36.),
            (0.042 - 0.018 * u) * size,
            if i < 31 { 0x172433 } else { 0xE2DAD0 },
        );
    }
    let breath = 0.005 * (t * 2.52).sin();
    // A continuous contour from neck to haunches. The white bib runs
    // between the two forelegs, which are planted on the same sill.
    for side in [-1., 1.] {
        let q = |x: f32, y: f32| place(side * x, y);
        let edge = [
            [0.0, 0.57],
            [0.12, 0.56],
            [0.141, 0.473],
            [0.185, 0.392],
            [0.191, 0.339],
            [0.247, 0.288],
            [0.279, 0.212],
            [0.287, 0.135],
            [0.278, 0.071],
            [0.246, 0.034],
            [0.211, 0.024],
            [0., 0.023],
        ];
        p.polygon(&edge.map(|[x, y]| q(x + breath * y, y)), 0x172333);
        p.polygon(
            &[
                [0.14, 0.42],
                [0.178, 0.36],
                [0.189, 0.24],
                [0.175, 0.12],
                [0.15, 0.041],
                [0.075, 0.018],
                [0.055, 0.083],
                [0.06, 0.314],
            ]
            .map(|[x, y]| q(x, y)),
            if side < 0. { 0x344256 } else { 0x263344 },
        );
        p.polygon(
            &[
                [0.136, 0.46],
                [0.181, 0.393],
                [0.198, 0.329],
                [0.252, 0.282],
                [0.279, 0.209],
                [0.287, 0.135],
                [0.262, 0.19],
                [0.238, 0.258],
                [0.181, 0.315],
            ]
            .map(|[x, y]| q(x, y)),
            if side < 0. { 0x5D96A6 } else { 0x9E5B57 },
        );
        p.oval(q(0.113, 0.033), [0.037 * size, 0.032 * size], 0xD6CED0);
        p.oval(q(0.119, 0.042), [0.028 * size, 0.022 * size], 0xF5E9D1);
        for dx in [0.092, 0.122] {
            p.line(q(dx, 0.014), q(dx + 0.003, 0.033), 0.002 * size, 0x928483);
        }
    }
    p.polygon(
        &[
            [-0.124, 0.54],
            [-0.146, 0.442],
            [-0.111, 0.46],
            [-0.114, 0.389],
            [-0.087, 0.413],
            [-0.071, 0.32],
            [-0.055, 0.35],
            [-0.018, 0.236],
            [0.044, 0.331],
            [0.054, 0.307],
            [0.073, 0.398],
            [0.109, 0.374],
            [0.111, 0.448],
            [0.135, 0.423],
            [0.112, 0.535],
        ]
        .map(|[x, y]| place(x, y + breath)),
        0xDCD2C4,
    );
    let tilt = 0.066 * smooth(0.78, 1.96, t) - 0.098 * smooth(7.43, 8.52, t);
    let look = 0.012 * smooth(1.1, 1.54, t) - 0.019 * smooth(7.1, 7.44, t);
    let (sn, cs) = tilt.sin_cos();
    let face = |x: f32, y: f32| place(x * cs - y * sn + look, y * cs + x * sn + 0.627 + breath);
    let scale = cam.scale(FOCUS);
    // Outer pinnae join the skull above the cheek; both share the head
    // transform, while only the very tips respond to a sound.
    for side in [-1., 1.] {
        let ear = |x: f32, y: f32| face(side * x, y);
        let flick = if side > 0. {
            0.032 * (1. - smooth(0., 0.28, (t - 7.31).abs()))
        } else {
            0.
        };
        p.polygon(
            &[
                [0.066, 0.125],
                [0.13, 0.20],
                [0.216 + flick, 0.285 - flick],
                [0.227 + flick, 0.258 - flick],
                [0.226, 0.12],
                [0.206, 0.003],
                [0.081, 0.045],
            ]
            .map(|[x, y]| ear(x, y)),
            0x182634,
        );
        p.polygon(
            &[
                [0.116, 0.123],
                [0.205 + flick, 0.247 - flick],
                [0.201, 0.097],
                [0.188, 0.055],
            ]
            .map(|[x, y]| ear(x, y)),
            0xA45362,
        );
        p.line(
            ear(0.21 + flick, 0.273 - flick),
            ear(0.223, 0.1),
            0.0045 * size,
            if side < 0. { 0x97D6D1 } else { 0xEAA67D },
        );
        for j in 0..5 {
            let h = j as f32 * 0.012;
            p.line(
                ear(0.187, 0.09 + h),
                ear(0.15, 0.117 + h),
                0.0027 * size,
                0xDB9183,
            );
        }
    }
    let head = [
        [-0.221, 0.055],
        [-0.19, 0.111],
        [-0.136, 0.158],
        [-0.061, 0.184],
        [0.013, 0.19],
        [0.11, 0.17],
        [0.167, 0.14],
        [0.21, 0.085],
        [0.23, -0.018],
        [0.247, -0.060],
        [0.222, -0.054],
        [0.24, -0.084],
        [0.204, -0.079],
        [0.192, -0.108],
        [0.122, -0.147],
        [0.057, -0.176],
        [-0.05, -0.178],
        [-0.139, -0.146],
        [-0.203, -0.105],
        [-0.236, -0.076],
        [-0.215, -0.07],
        [-0.245, -0.046],
        [-0.231, -0.018],
    ];
    p.polygon(&head.map(|[x, y]| face(x, y)), 0x1B2737);
    p.glow(
        face(-0.096, 0.067),
        [0.076 * size, 0.117 * size],
        0x42778A,
        0.58,
    );
    p.glow(
        face(0.142, 0.045),
        [0.052 * size, 0.125 * size],
        0x764750,
        0.52,
    );
    for side in [-1., 1.] {
        for j in 0..19 {
            let v = j as f32 / 18.;
            let a = side * (0.183 + 0.035 * (v * 3.14).sin());
            p.line(
                face(a, 0.094 - 0.17 * v),
                face(a + side * (0.006 + 0.024 * v), 0.102 - 0.19 * v),
                0.0024 * size,
                if side < 0. { 0x67999F } else { 0xCE896D },
            );
        }
    }
    p.polygon(
        &[
            [-0.013, 0.119],
            [-0.034, 0.016],
            [-0.082, -0.045],
            [-0.154, -0.071],
            [-0.121, -0.124],
            [-0.053, -0.17],
            [0.036, -0.17],
            [0.118, -0.128],
            [0.147, -0.071],
            [0.066, -0.039],
            [0.021, 0.019],
        ]
        .map(|[x, y]| face(x, y)),
        0xF1E6D3,
    );
    let blink = [2.92, 5.73, 8.73, 11.36]
        .into_iter()
        .map(|u| smooth(0.017, 0.165, (t - u).abs()))
        .fold(1_f32, f32::min)
        .max(0.02);
    // Both eyes track the same off-screen motion. The head follows
    // slowly, while the iris moves in short saccades between fixations.
    let gaze = 0.025 * smooth(0.96, 1.14, t) - 0.043 * smooth(3.12, 3.28, t)
        + 0.018 * smooth(4.5, 4.7, t)
        + 0.024 * smooth(6.13, 6.32, t)
        - 0.048 * smooth(8.42, 8.6, t)
        + 0.026 * smooth(10.43, 10.64, t);
    let lift = 0.006 * (smooth(3.1, 3.34, t) - smooth(4.61, 4.77, t))
        - 0.005 * (smooth(7.43, 7.6, t) - smooth(8.6, 8.89, t));
    let aperture = 0.014 - 0.005 * smooth(4.13, 7.13, t) + 0.004 * smooth(9.2, 11.58, t);
    for side in [-1., 1.] {
        let eye = |x: f32, y: f32| face(side * (0.103 + x), 0.027 + 0.17 * x + y * blink);
        for (r, ink) in [(1.16, 0x0C1726), (0.96, 0xBDD685)] {
            let pts = std::array::from_fn::<_, 24, _>(|j| {
                let a = std::f32::consts::TAU * j as f32 / 24.;
                eye(
                    0.061 * r * a.cos(),
                    0.035 * r * a.sin() * (0.74 + 0.26 * a.sin().abs()),
                )
            });
            p.polygon(&pts, ink);
        }
        let pupil = eye(gaze * side, lift);
        p.oval(pupil, [aperture * scale, 0.028 * scale * blink], 0x0D222B);
        if blink > 0.4 {
            p.oval(
                [pupil[0] - 0.006 * size, pupil[1] - 0.012 * blink * size],
                [0.0047 * size, 0.008 * blink * size],
                0xFFFAE3,
            );
        }
        let muzzle = |x: f32, y: f32| face(side * x, y);
        p.oval(
            muzzle(0.051, -0.092),
            [0.035 * size, 0.038 * size],
            0xFFF0D7,
        );
        p.line(
            muzzle(0., -0.083),
            muzzle(0.022, -0.107),
            0.0032 * size,
            0x714B55,
        );
        p.line(
            muzzle(0.022, -0.107),
            muzzle(0.047, -0.104),
            0.002 * size,
            0x714B55,
        );
        for j in 0..4 {
            let v = j as f32;
            let a = muzzle(0.074 + 0.007 * (v % 2.), -0.069 - 0.011 * v);
            p.oval(a, [0.0021 * size, 0.003 * size], 0x8B6260);
            let mid = muzzle(0.21, -0.035 - v * 0.028);
            let end = muzzle(0.328 + hash(j, 14) * 0.041, -0.024 - v * 0.052);
            p.line(a, mid, 0.0016 * size, 0xF5DECD);
            p.line(mid, end, 0.0014 * size, 0xE7D7C8);
        }
    }
    p.polygon(
        &[
            face(-0.034, -0.046),
            face(0.030, -0.046),
            face(0.027, -0.062),
            face(0., -0.083),
            face(-0.026, -0.063),
        ],
        0xA55560,
    );
    p.line(
        face(-0.021, -0.05),
        face(0.019, -0.05),
        0.003 * size,
        0xF3ACA0,
    );
}

pub(super) fn take(p: &mut Painting, t: f32) {
    let cam = lens(t);
    lane(p, cam, t);
    cat(p, cam, t);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lens_holds_the_subject_scale_and_changes_the_background() {
        assert!((lens(4.).scale(FOCUS) - lens(10.).scale(FOCUS)).abs() < 0.0001);
        assert!(lens(10.).scale([0., 1., 14.]) > lens(4.).scale([0., 1., 14.]) * 3.5);
        assert!(lens(4.).scale(FOCUS) > 8. * lens(0.).scale(FOCUS));
    }
}
