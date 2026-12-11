//! Morning to evening, seen from the same shop entrance.
use super::*;
pub(in super::super) struct Sun {
    // Each visible surface in doorway coordinates before applying the sun direction.
    empty_shop: Vec<(f32, f32, f32)>,
    surfaces: Vec<(f32, f32, f32)>,
    shutter: Art,
    wear: Vec<(usize, Color, f32)>,
    lamplight: Vec<f32>,
    shadow_depth: Vec<f32>,
    shadow_width: usize,
    shadow_height: usize,
    canopy: super::canopy::Tree,
    street: super::passerby::Street,
    dining: super::diners::DiningRoom,
}
struct Daylight {
    progress: f32,
    hour: f32,
    direction: Pt,
    sky: Color,
    beam: Color,
    lamps: f32,
    normal: [f32; 3],
}

impl Daylight {
    fn at(t: f32) -> Self {
        let progress = (t / super::super::duration(48)).clamp(0., 1.);
        let hour = lerp(7., 19., progress);
        // Sun angles in the same metric space as the diners and the tree.
        // One unit of room depth equals 233 units along the facade or floor.
        let bearing = ((hour - 12.5) * 10.).to_radians();
        let elevation = 0.92 * (PI * (hour - 6.16) / 12.30).sin().max(0.);
        let (sb, cb) = bearing.sin_cos();
        let (se, ce) = elevation.sin_cos();
        let normal = [sb * ce, se, cb * ce];
        let direction = (-233.33 * sb / cb, -233.33 * se / (cb * ce));
        let dusk = ease(16.7, 19., hour);
        let high = ease(0.04, 0.63, se);
        let sky = mix(
            mix([0.68, 0.75, 0.87], [0.96, 1.00, 1.04], high),
            [0.22, 0.29, 0.42],
            dusk,
        );
        let beam = mul(
            mix([1.03, 0.64, 0.39], [0.92, 0.85, 0.73], high),
            ease(0., 0.15, se),
        );
        Self {
            progress,
            hour,
            direction,
            sky,
            beam,
            normal,
            lamps: ease(17.84, 18.02, hour),
        }
    }

    /// Ramp up/down briefly at the stops and travel at constant speed between them.
    fn hem(t: f32) -> f32 {
        let u = (t / 7.).clamp(0., 1.);
        let ramp = 0.06;
        let travel = if u < ramp {
            u * u / (2. * ramp)
        } else if u > 1. - ramp {
            1. - ramp - (1. - u).powi(2) / (2. * ramp)
        } else {
            u - ramp * 0.5
        };
        lerp(506., 66., travel / (1. - ramp))
    }
    fn street_sun(&self, ray_x: f32, ray_y: f32) -> f32 {
        // The opposite block intercepts low sun. Use the parapets at their
        // own depth, so daylight reaches the lintel before the paving.
        let roof_z = -5.6;
        let x = ray_x - roof_z * self.direction.0;
        let y = ray_y - roof_z * self.direction.1;
        let parapet = -76. - 91. * ease(-190., -180., x) + 63. * ease(470., 481., x)
            - 52. * ease(940., 951., x);
        ease(parapet + 12., parapet - 12., y)
    }

    fn expose(&self, material: Color, sky: f32, sun: f32) -> Color {
        std::array::from_fn(|i| {
            let v =
                material[i] * (sky * self.sky[i] + sun * self.beam[i]) + [0.021, 0.024, 0.025][i];
            if v > 0.84 {
                0.84 + (v - 0.84) / (1. + 6. * (v - 0.84))
            } else {
                v
            }
        })
    }
}

pub(super) struct StreetLight<'a> {
    day: &'a Daylight,
    tree: &'a super::canopy::Tree,
}
impl StreetLight<'_> {
    pub(super) fn on_clothing(
        &self,
        albedo: Color,
        x: f32,
        y: f32,
        z: f32,
        turn: f32,
        height: f32,
    ) -> Color {
        let (dx, dy) = self.day.direction;
        let sun = self.tree.transmission(x + z * dx, y + z * dy, z)
            * self.day.street_sun(x + z * dx, y + z * dy);
        // The observer and sun are both on the street side of the facade.
        // Across a rounded shoulder only the sun-facing plane takes the full beam.
        let facing =
            (0.68 + 0.45 * turn * -self.day.normal[0] - 0.18 * turn * turn).clamp(0.12, 1.);
        let sky = 0.60 + 0.12 * height;
        let lit = self.day.expose(albedo, sky, (0.025 + 0.975 * sun) * facing);
        [0.2126 * lit[0] + 0.7152 * lit[1] + 0.0722 * lit[2]; 3]
    }
}

fn shutter_material(w: usize, h: usize) -> Art {
    let mut strip = Art::new(w, h);
    strip.area(124., 0., 896., 448., |x, h, _| {
        let row = (h / 15.).floor();
        let q = h.rem_euclid(15.);
        let roll =
            0.59 + 0.21 * ease(1., 4., q) - 0.15 * ease(8., 13., q) - 0.29 * ease(1.7, 0.3, q)
                + 0.26 * ease(2., 0., (q - 3.1).abs());
        let stain = noise(x * 0.015, h * 0.011) * 0.21
            + noise(x * 0.16, h * 0.006) * 0.09
            + 0.085 * hash(x as i32, h as i32);
        let wear = ease(33., 8., (x - 128.).min(892. - x)) + 0.46 * ease(78., 4., h);
        let metal = grad(
            0x1c3539,
            0xacb9ae,
            roll + stain - 0.22 + 0.09 * rnd(row as i32),
        );
        let paint = mix(
            metal,
            c(0x784c35),
            wear * ease(0.41, 0.78, noise(x * 0.094, h * 0.1)),
        );
        paint
    });
    strip
}

// Trace the pendant lights through the open doorway to the pavement.
// The sill is slightly higher than the pavement and the tables intercept
// some rays. All distances here are in the shop's world coordinates.
fn lamp_irradiance(u: f32, v: f32, z: f32) -> f32 {
    let outside = z <= 0.;
    if outside && v < 503. {
        return 0.;
    }
    let mut pool = if outside {
        // The illuminated floor itself is a diffuse source behind the sill.
        // Its visible solid angle shrinks as the pavement recedes.
        0.36 * ease(128., 210., u) * ease(892., 810., u) / (1. + 3.4 * z.abs()).powi(2)
    } else {
        0.26
    };
    for (x, y, depth, power) in [
        (227., 95., 0.82, 1.43),
        (796., 95., 0.82, 1.43),
        (510., 85., 2.4, 1.28),
        (764., 152., 3.46, 0.95),
    ] {
        let h = v - y;
        let r2 = (u - x).powi(2) + ((z - depth) * 233.33).powi(2);
        let spread = 95. + 0.65 * h.max(0.);
        let light = power * ease(-8., 57., h)
            / (1. + r2 / (spread * spread)).powi(2)
            / (1. + h * h / 125000.);
        if !outside {
            pool += light;
            continue;
        }
        let door = -z / (depth - z);
        let jamb = lerp(u, x, door);
        let soft = 2.2 + 9. * door;
        let clear = ease(128. - soft, 128. + soft, jamb) * ease(892. + soft, 892. - soft, jamb);
        if clear <= 0. {
            continue;
        }
        let cut = (v - 374.) / h; // from the receiving point up to tabletop height
        let table_x = lerp(u, x, cut);
        let table_z = lerp(z, depth, cut);
        let dx = ((table_x - 510.).abs() - 221.).abs();
        let across = ease(117., 98., dx);
        let along = ease(0.43, 0.59, table_z) * ease(1.35, 1.19, table_z);
        // A small fraction of the light reaches the street after reflecting
        // from the floor and jambs; that part has no sharp furniture shadow.
        pool += light * clear * (1. - 0.66 * across * along);
    }
    pool
}

impl Sun {
    pub(super) fn new(p: &Art, depth: &[f32], aged: &Art) -> Self {
        let surfaces: Vec<_> = depth
            .iter()
            .enumerate()
            .map(|(i, &z)| {
                let x = ((i % p.w) as f32 + 0.5) * p.unit;
                let y = ((i / p.w) as f32 + 0.5) * p.unit;
                let scale = 1. + z * 0.32;
                (510. + (x - 510.) * scale, 252. + (y - 252.) * scale, z)
            })
            .collect();
        // Store only marks that survive furniture and dish occlusion.
        let wear =
            p.px.iter()
                .zip(&aged.px)
                .enumerate()
                .filter_map(|(i, (a, b))| {
                    if a == b {
                        return None;
                    }
                    let (u, v, z) = surfaces[i];
                    let start = 0.34 * noise(u * 0.028 + 19. * z, v * 0.06);
                    Some((i, std::array::from_fn(|c| b[c] - a[c]), start))
                })
                .collect();
        let lamplight = surfaces
            .iter()
            .map(|&(u, v, z)| {
                if z == 0. && v >= 506. {
                    let depth = (254. / (v - 252.) - 1.) / 0.32;
                    let floor_x = 510. + (u - 510.) * (1. + 0.32 * depth);
                    let face = if v > 509. && v < 519. { 0.54 } else { 1. };
                    face * lamp_irradiance(floor_x, 506., depth)
                } else {
                    lamp_irradiance(u, v, z)
                }
            })
            .collect();
        let shadow_width = p.w.div_ceil(2).clamp(2, 255);
        let shadow_height = (shadow_width * 600).div_ceil(1020);
        Self {
            shutter: shutter_material(p.w, p.h),
            wear,
            lamplight,
            empty_shop: surfaces.clone(),
            surfaces,
            shadow_depth: vec![5.; shadow_width * shadow_height],
            shadow_width,
            shadow_height,
            canopy: super::canopy::Tree::new(),
            street: super::passerby::Street::new(),
            dining: super::diners::DiningRoom::new(p),
        }
    }

    // Cast from the current sun direction so a table and the patch it shades
    // stay together as the light moves across the entrance.
    fn cast_shadows(&mut self, (dx, dy): Pt) {
        self.shadow_depth.fill(5.);
        let scale = self.shadow_width as f32 / 1020.;
        for &(u, v, z) in &self.surfaces {
            if z <= 0.01 {
                continue;
            }
            let col = ((u + z * dx) * scale).floor() as i32;
            let row = ((v + z * dy) * scale).floor() as i32;
            if (0..self.shadow_width as i32).contains(&col)
                && (0..self.shadow_height as i32).contains(&row)
            {
                let cell = &mut self.shadow_depth[row as usize * self.shadow_width + col as usize];
                *cell = cell.min(z);
            }
        }
    }

    fn visible_sun(&self, u: f32, v: f32, z: f32, hem: f32) -> f32 {
        let aperture = ease(126., 134., u)
            * ease(892., 884., u)
            * ease(hem - 2., hem + 5., v)
            * ease(509., 503., v);
        if aperture == 0. {
            return 0.;
        }
        let scale = self.shadow_width as f32 / 1020.;
        let col = (u * scale - 0.5).clamp(0., (self.shadow_width - 1) as f32);
        let row = (v * scale - 0.5).clamp(0., (self.shadow_height - 1) as f32);
        let lit = |x: usize, y: usize| {
            let nearest = self.shadow_depth[y * self.shadow_width + x];
            ease(z - 0.22, z - 0.06, nearest)
        };
        let (x, y) = (col as usize, row as usize);
        let (nx, ny) = (
            (x + 1).min(self.shadow_width - 1),
            (y + 1).min(self.shadow_height - 1),
        );
        aperture
            * lerp(
                lerp(lit(x, y), lit(nx, y), col.fract()),
                lerp(lit(x, ny), lit(nx, ny), col.fract()),
                row.fract(),
            )
    }

    pub(in super::super) fn open(&mut self, p: &mut Art, t: f32) {
        let day = Daylight::at(t);
        let hem = Daylight::hem(t);
        let (dx, dy) = day.direction;
        self.surfaces.copy_from_slice(&self.empty_shop);
        self.canopy.cast(day.direction, t);
        for &(i, delta, start) in &self.wear {
            let age = ease(start, (start + 0.65).min(1.), day.progress);
            for c in 0..3 {
                p.px[i][c] += delta[c] * age;
            }
        }
        self.street.pose(t);
        self.dining.update(t);
        // The clock face is painted on the back wall at its projected scale.
        let clock = (510. + (554. - 510.) * 0.59, 252. + (160. - 252.) * 0.59);
        p.line(
            clock,
            rot(clock.0, clock.1, 8.7, day.hour * TAU / 12. - PI * 0.5),
            2.2,
            0x302321,
        );
        p.line(
            clock,
            rot(clock.0, clock.1, 12.4, day.hour.fract() * TAU - PI * 0.5),
            1.5,
            0x302321,
        );
        p.oval(clock.0, clock.1, 1.8, 1.8, 0x87382a);
        self.dining.paint(p, &mut self.surfaces, None);
        self.cast_shadows(day.direction);
        let w = p.w;
        let unit = p.unit;
        // Corrugation and wear travel with the door. The projected leaves never do.
        p.area(128., 67., 892., hem, |x, y, _| {
            mul(
                self.shutter.at(x, hem - y),
                0.72 + 0.28 * ease(68., 108., y),
            )
        });
        if hem > 76. {
            p.fade(128., hem - 10., 764., 11., 0x84938a, 0x26373a);
            for x in [206., 505., 810.] {
                let top = (hem - 35.).max(67.);
                if top < hem - 11. {
                    p.fade(x - 19., top, 38., hem - 10. - top, 0x525e57, 0x242a2b)
                }
                if hem > 94. {
                    p.line((x - 15., hem - 23.), (x + 15., hem - 23.), 5., 0x172327);
                    p.line((x - 14., hem - 25.), (x + 14., hem - 25.), 2., 0xd1ceb5)
                }
            }
        }
        let wind = t * 1.72;
        let mut i = 0;
        for j in 0..p.h {
            let y = (j as f32 + 0.5) * unit;
            let shutter_normal =
                (day.normal[2] + day.normal[1] * 0.22 * ((hem - y) * TAU / 15.).sin()).max(0.);
            for k in 0..w {
                let x = (k as f32 + 0.5) * unit;
                let shutter = x >= 128. && x <= 892. && y >= 67. && y < hem + 1.;
                let (u, v, z) = if shutter {
                    (x, y, 0.)
                } else {
                    self.surfaces[i]
                };
                let floor = (v - 506.).abs() < 2. && (z > 0. || y > 519.);
                let normal = if floor {
                    day.normal[1]
                } else if z > 0. && ((u - 510.).abs() - 382.).abs() < 2. {
                    ((510. - u).signum() * day.normal[0]).max(0.)
                } else if shutter {
                    shutter_normal
                } else {
                    day.normal[2]
                };
                let (u, v) = (u + z * dx, v + z * dy);
                let trans = if z > 0.01 {
                    self.visible_sun(u, v, z, hem)
                } else {
                    1.
                };

                // Diffuse skylight survives in the back of the shop; grazing light
                // has less contrast on the returns than on the street.
                let inside = ease(0., 0.26, z);
                let deep = ease(0.24, 2.95, z);
                let side = ease(345., 380., ((x - 510.) * (1. + z * 0.32)).abs()) * inside;
                let direct = (1. - 0.48 * deep) * (1. - 0.67 * side);
                let sun = if trans > 0. && day.normal[1] > 0. {
                    let d = lerp(
                        self.canopy.transmission(u, v, z),
                        0.51,
                        0.36 * deep + 0.28 * side,
                    );
                    let shadow = self.street.projected_shadow(u, v, z, day.direction);
                    day.street_sun(u, v)
                        * trans
                        * (0.2 + 0.9 * normal)
                        * direct
                        * (0.025 + 0.975 * d)
                        * (1. - shadow)
                } else {
                    0.
                };
                let a = p.px[i];
                let bounce = if shutter {
                    0.67
                } else {
                    0.47 + 0.13 * ease(150., 300., y) + inside * (0.13 + 0.1 * deep + 0.064 * side)
                };
                p.px[i] = day.expose(a, bounce, sun);
                if inside > 0. {
                    let skylight = (0.038 + 0.027 * deep) * inside * ease(506., 210., hem);
                    p.px[i] = mix(p.px[i], c(0xffdfac), skylight * (1. - 0.91 * day.lamps));
                }
                if day.lamps > 0. && !shutter {
                    let light = day.lamps * self.lamplight[i];
                    for (channel, warmth) in [1.0, 0.82, 0.58].into_iter().enumerate() {
                        let glow = a[channel] * light * warmth;
                        p.px[i][channel] += glow / (1. + glow * 0.6);
                    }
                }
                i += 1;
            }
        }
        if day.lamps > 0. {
            for (x, y, s) in [(285., 120., 1.), (738., 120., 1.), (510., 155., 0.66)] {
                p.glow(x, y + 16. * s, 40. * s, 18. * s, 0xffcc83, 0.24 * day.lamps);
                p.egg(
                    x,
                    y + 13. * s,
                    25. * s,
                    3.9 * s,
                    0.,
                    0xffe1a7,
                    0.96 * day.lamps,
                );
                p.egg(x, y + 15. * s, 6.2 * s, 4. * s, 0., 0xffebcb, day.lamps);
            }
        }
        if hem < 263. {
            let steam = ease(263., 213., hem);
            for k in 0..3 {
                let j = k as f32;
                let x = if k == 2 { 655. } else { 597. + j * 10. };
                p.area(x - 24., hem.max(155.), x + 85., 251., |u, v, b| {
                    let h = (251. - v) / 96.;
                    let a = u - x - h * h * 28. - (h * 12. - t * 2.7 + j).sin() * (3. + 12. * h);
                    let z =
                        ease(10. + h * 30., 0., a.abs()) * ease(1., 0.26, h) * ease(0., 0.052, h);
                    mix(
                        b,
                        c(0xfaf4e5),
                        steam
                            * z
                            * (0.17 + 0.47 * noise(u * 0.064, v * 0.057 + t * 1.4 + j))
                            * if k == 2 { 0.47 } else { 0.85 },
                    )
                })
            }
            p.glow(
                610.,
                254.,
                19.,
                3.,
                0xffebc6,
                ease(250., 235., hem) * (0.42 + 0.07 * wind.sin()),
            );
        }
        let light = StreetLight {
            day: &day,
            tree: &self.canopy,
        };
        self.dining.paint(p, &mut self.surfaces, Some(&light));
        self.street.paint(p, &self.surfaces, &light);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pendant_spill_falls_through_the_door_and_stops_at_the_jamb() {
        let sill = lamp_irradiance(510., 506., 0.);
        let outside = lamp_irradiance(510., 506., -0.6);
        assert!(sill > outside && outside > 0.12);
        assert_eq!(lamp_irradiance(65., 505., 0.), 0.);
        assert_eq!(lamp_irradiance(510., 280., 0.), 0.);
    }
    #[test]
    fn shutter_stays_open_after_seven_seconds_while_the_clock_advances() {
        for (seconds, hour, hem) in [
            (0., 7., 506.),
            (3.5, 9.1875, 286.),
            (7., 11.375, 66.),
            (8., 12., 66.),
            (16., 17., 66.),
            (19.2, 19., 66.),
        ] {
            let day = Daylight::at(seconds);
            assert!((day.hour - hour).abs() < 0.001);
            assert!((Daylight::hem(seconds) - hem).abs() < 0.002);
        }
        let dawn = Daylight::at(0.).direction;
        let noon = Daylight::at(8.).direction;
        let afternoon = Daylight::at(16.).direction;
        assert!(dawn.0 > 0. && afternoon.0 < 0.);
        assert!(noon.1 < dawn.1 && noon.1 < afternoon.1);
    }
}
