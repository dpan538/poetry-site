//! Alternate lighting for the lake study. The original scene keeps its
//! terrain and playback settings. Here, both sets of rays look west so
//! the sunlit facets face the moon and correspond to the view in the water.
use super::*;

const MOON_X: f32 = 0.168;
const MOON_Y: f32 = 0.18;
const HORIZON: f32 = 0.565;
fn shore(x: f32) -> f32 {
    lake_shore_y(1. - x)
}

// Static conifer groups break up the mechanical spacing from the
// original bank. All needles are attached to a tree above the water.
fn copse(image: &mut Artwork, x: f32, foot: f32, h: f32, seed: i32) {
    let hw = h * (0.095 + 0.064 * hash(seed, 37));
    let lean = h * (hash(seed, 40) - 0.5) * 0.074;
    let w = image.w as f32;
    let hgt = image.h as f32;
    let start = ((x - hw * 1.5) * w) as usize;
    let end = ((x + hw * 1.5) * w).ceil().min(w) as usize;
    for row in ((foot - h) * hgt) as usize..(foot * hgt).ceil().min(hgt) as usize {
        let y = (row as f32 + 0.5) / hgt;
        let d = (y - foot + h) / h;
        if !(0. ..=1.).contains(&d) {
            continue;
        }
        let cx = x + lean * (1. - d);
        for col in start..end {
            let u = (col as f32 + 0.5) / w;
            let z = u - cx;
            let q = d - 0.29 * z.abs() / hw;
            let tier = (q * 10.61 + 0.37 * hash(seed, 6)).rem_euclid(1.);
            let lace = 0.78 + 0.35 * hash(row as i32 + seed, col as i32);
            let width = hw * (0.04 + 0.96 * d) * (0.43 + 0.72 * smooth(0.09, 0.96, tier)) * lace;
            let trunk = z.abs() < hw * 0.058;
            if (!trunk && (z.abs() > width || d > 0.92)) || (foot < 0.72 && y > shore(u)) {
                continue;
            }
            let value = 0.054
                + 0.061 * lace
                + 0.12 * smooth(0.26, 0.02, h)
                + 0.094 * smooth(0.31, 0.94, -z / width) * smooth(0.48, 0.94, tier);
            image.base[row * image.w + col] =
                Sample::new([0.56 * value, 0.81 * value, value], Material::Leaves);
        }
    }
}

impl Artwork {
    pub(in crate::scene) fn silver(w: usize, h: usize) -> Self {
        let mut r = Self::layers(3, w, h, false);
        for row in r.base.chunks_mut(w) {
            row.reverse()
        }
        for row in r.reflected_terrain.chunks_mut(w) {
            row.reverse()
        }
        // A narrow strip of rock under the trees joins the roots to
        // the bank. A soft foreshore also grounds the nearer silhouettes.
        for i in 0..w * h {
            let x = ((i % w) as f32 + 0.5) / w as f32;
            let y = ((i / w) as f32 + 0.5) / h as f32;
            let d = shore(x) - y;
            if (0. ..0.032).contains(&d) {
                let h = 0.008 + 0.012 * noise(x * 83., 65.);
                let low = 0.16 + 0.12 * noise(32. * x, y * 111.);
                r.base[i].coat(
                    [low * 0.67, low * 0.84, low],
                    smooth(h, 0.0, d),
                    Material::Solid,
                );
            }
            if y <= 0.65 {
                continue;
            }
            let inset = if x < 0.5 { x * 1.24 } else { 1. - x };
            let crag = 0.025 * noise(27. * x, 12.8)
                + 0.011 * noise(109. * x, 57.)
                + 0.006 * noise(282. * x, 83.3);
            let stone = 0.829 + 0.98 * inset + crag;
            if y > stone {
                let rim = smooth(0.018, 0., y - stone);
                let l = 0.065 + 0.108 * fbm(39. * x, 49. * y, 2) + 0.068 * rim;
                r.base[i] = Sample::new([0.59 * l, 0.78 * l, l], Material::Solid)
            }
        }
        for j in 0..513 {
            let x = hash(j, 7);
            let cluster = noise(x * 21., 46.73);
            let h = (0.008 + 0.052 * hash(j, 93)) * (0.36 + cluster * 1.1);
            copse(&mut r, x, shore(x) - 0.008 * hash(j, 67), h, 355 + j);
        }
        for (x, y, h, seed) in [
            (0.077, 0.965, 0.143, 965),
            (0.011, 0.962, 0.33, 37),
            (0.047, 0.938, 0.206, 451),
            (0.887, 0.992, 0.124, 81),
            (0.918, 0.976, 0.191, 16),
            (0.944, 0.965, 0.152, 172),
            (0.977, 0.994, 0.377, 52),
            (0.999, 0.928, 0.258, 304),
        ] {
            copse(&mut r, x, y, h, seed);
        }
        r
    }

    fn cloud_cover(&self, x: f32, y: f32, t: f32) -> f32 {
        let far = sample_sheet(&self.cloud, x * 194. + t * 1.1, 20. + y * 110.);
        let wisps = sample_sheet(&self.cloud, x * 336. + t * 3.42, 39. + y * 139.);
        let falloff = smooth(0.485, 0.16, y);
        (0.61 * far + 0.39 * wisps) * falloff
    }

    fn silver_sky(&self, x: f32, y: f32, t: f32) -> Color {
        let dist = (x - MOON_X).hypot((y - MOON_Y) / 1.7);
        let body = smooth(0.32, 0.0, dist);
        let mut sky = mix(
            [0.067, 0.095, 0.162],
            [0.245, 0.401, 0.561],
            smooth(-0.02, 0.432, y),
        );
        sky = mix(sky, [0.62, 0.751, 0.881], body * body * 0.414);
        // A star has an optical footprint, not a whole rectangular cell.
        let a = x * 54.;
        let b = y * 32.;
        let i = a as i32;
        let j = b as i32;
        let seed = hash(i, j);
        if seed > 0.903 && dist > 0.036 {
            let r = ((a.fract() - 0.22 - 0.56 * hash(123 + i, j))
                .hypot(b.fract() - 0.23 - 0.54 * hash(i - 524, j)))
                * self.w as f32
                / 54.;
            let weight =
                (0.38 + 0.56 * hash(j, i)) * (0.92 + 0.08 * (2.51 * t + 719. * seed).sin());
            let point = smooth(1.37, 0.07, r) * weight;
            sky = mix(sky, [0.82, 0.889, 1.], point);
        }
        let lunar = moon(sky, x, y, [MOON_X, MOON_Y], 0.032, true);
        let density = self.cloud_cover(x, y, t);
        let cloud = mix(
            [0.215, 0.304, 0.407],
            [0.72, 0.804, 0.88],
            0.16 + 0.57 * body + 0.12 * density,
        );
        mix(lunar, cloud, density * 0.74)
    }
    pub(in crate::scene) fn refine(&mut self, t: f32) {
        if self.last == t {
            return;
        }
        self.last = t;
        let w = self.w;
        let h = self.h;
        let open = 1. - self.cloud_cover(MOON_X, MOON_Y, t);
        let clearing = smooth(1., 14., t);
        // Render the air and solid bank before any reflected rays. Shadows
        // on snow follow cloud cover, with relief anchored to the summits.
        for (i, &sample) in self.base.iter().enumerate() {
            let mut s = sample;
            if s.material == Material::Water {
                continue;
            }
            let x = ((i % w) as f32 + 0.5) / w as f32;
            let y = ((i / w) as f32 + 0.5) / h as f32;
            let lum = s.color[1];
            if s.material == Material::Air {
                s.color = self.silver_sky(x, y, t);
            } else if s.material == Material::Solid && y < 0.59 {
                let u = 1. - x;
                let tilt = u
                    - 0.10
                    - 0.24 * smooth(0.14, 0.29, u)
                    - 0.36 * smooth(0.39, 0.65, u)
                    - 0.2 * smooth(0.78, 0.94, u);
                let face = (u - tilt * 0.97 * y) * 73. + self.haze[i] * 1.75;
                let folds = ridged(face, y * 9.) + 0.35 * ridged(face * 4., y * 61.);
                let shadow = smooth(0.31, 1.04, folds) * smooth(0.15, 0.46, y);
                let cover = self.cloud_cover(x * 0.87, y * 0.42, t - 1.46);
                let snow =
                    lum.min(1.071) * (0.91 + 0.16 * open - 0.21 * cover) * (1. - 0.36 * shadow);
                let rock = [0.51 * lum, 0.72 * lum, 0.97 * lum];
                s.color = mix(
                    rock,
                    [snow * 0.85, snow * 0.972, snow * 1.03],
                    smooth(0.21, 0.72, lum),
                );
            } else {
                s.color = [lum * 0.59, lum * 0.86, lum * 1.17];
            }
            if (0.403..0.676).contains(&y) {
                let veil = (0.29
                    + 0.57 * noise(x * 7. - t * 0.081, y * 34.)
                    + 0.14 * noise(18. * x - 0.081 * t, y * 71.))
                    * smooth(0.108, 0.0, (y - 0.54 - 0.023 * self.haze[i]).abs());
                s.color = mix(
                    s.color,
                    [0.572, 0.711, 0.813],
                    (0.79 - 0.61 * clearing) * veil,
                );
            }
            self.current[i] = s
        }
        for i in 0..self.base.len() {
            let mut s = self.base[i];
            if s.material != Material::Water {
                continue;
            }
            let x = ((i % w) as f32 + 0.5) / w as f32;
            let y = ((i / w) as f32 + 0.5) / h as f32;
            let z = ((y - HORIZON) / (1. - HORIZON)).clamp(0., 1.);
            let v = (y - 0.56) * 1.91;
            let chop = noise(39. * x + 0.26 * t, v * 78. - t * 0.88) - 0.5;
            let swell = 0.55 * (197. * y + 26. * x - t * 1.62).sin()
                + 0.3 * (8.1 * x - 133. * y + t * 1.2).sin();
            let horizontal = chop + 0.37 * (94. * x - 63. * y + t * 1.32).cos();
            let slope = swell + chop * 1.21;
            let sx = (x + horizontal * (0.0021 + 0.018 * z)).clamp(0.0, 0.999);
            let sy = y + slope * (0.002 + 0.015 * z);
            let col = (sx * w as f32) as usize;
            let row = (sy * h as f32).clamp(0., h as f32 - 1.) as usize;
            let hit = self.reflected_terrain[row * w + col];
            let near = shore((col as f32 + 0.5) / w as f32);
            let terrain = if let Some(snow) = hit {
                let l = snow[1];
                [l * 0.736, l * 0.886, l * 1.08]
            } else {
                self.silver_sky(sx, 2. * HORIZON - sy, t)
            };
            let view = if sy < near + 0.077 {
                // A sub-pixel margin can round back into the water. Clamp
                // to the last bank pixel in this column, using its centre,
                // so a reflected ray only samples the completed land pass.
                let shore_row = (near * h as f32 - 0.5).floor() as usize;
                let bank_row = (((2. * near - sy) * h as f32) as usize).min(shore_row);
                let j = bank_row * w + col;
                if self.base[j].material == Material::Water {
                    terrain
                } else {
                    mix(
                        terrain,
                        self.current[j].color,
                        smooth(0.073, 0.012, sy - near),
                    )
                }
            } else {
                terrain
            };
            let source = mix(
                view,
                [0.23, 0.34, 0.43],
                0.29 * smooth(0.11, 0.004, y - near),
            );
            let fresnel = 0.26 + 0.52 * (1. - z).powi(2);
            let mut water = mix([0.086, 0.163, 0.281], source, fresnel);
            let dist = (x - MOON_X + 0.044 * horizontal + 0.014 * slope).abs();
            let streak =
                smooth(0.011 + 0.071 * z, 0.0, dist) * smooth(-0.22, 0.8, slope + 0.33 * chop);
            let core = smooth(0.146, 0.0, (2. * HORIZON - y - MOON_Y).abs());
            let light = (0.36 + 0.47 * open + 0.134 * core) * smooth(0.65, 0.861, y);
            water = mix(water, [0.81, 0.903, 0.972], light * streak);
            let fog = noise(x * 7. - t * 0.081, y * 34.) * smooth(0.107, 0.0, (y - 0.54).abs());
            s.color = mix(
                gain(water, 0.965 + 0.081 * slope),
                [0.55, 0.672, 0.768],
                (0.49 - 0.31 * clearing) * fog,
            );
            self.current[i] = s
        }
        crate::scene::additional_studies::ninth::heron::roost(&mut self.current, w, h, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_reflection_cannot_read_the_previous_surface() {
        for (w, h) in [(102, 60), (204, 120), (255, 150)] {
            let mut lake = Artwork::silver(w, h);
            for sample in &mut lake.current {
                sample.color = [f32::NAN; 3];
            }
            lake.refine(0.);
            assert!(
                lake.current
                    .iter()
                    .all(|v| v.color.iter().all(|q| q.is_finite()))
            );
            let first = lake.current.clone();
            lake.refine(9.2);
            lake.refine(0.);
            assert!(
                first
                    .iter()
                    .zip(&lake.current)
                    .all(|(a, b)| a.color == b.color)
            );
        }
    }
}
