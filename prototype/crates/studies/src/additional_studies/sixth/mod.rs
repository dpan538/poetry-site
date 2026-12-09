//! Ten published, seekable MANIFOLD studies.
mod camera;
mod cinema;
mod city;
mod interiors;
mod park;
mod posters;
mod river;
mod room;
mod second;
mod tea;

use super::super::{Material, Sample, smooth};
use super::paint::Painting;

pub(crate) const PHOTO: u8 = 28;
pub(crate) const TRASH: u8 = 29;
pub(crate) const TELECINE: u8 = 30;
pub(crate) const ROARING: u8 = 31;
pub(crate) const SIDE: u8 = 32;
pub(crate) const UNWORTHY: u8 = 33;
pub(crate) const TRACES: u8 = 34;
pub(crate) const ROOM: u8 = 35;
pub(crate) const GREEN_TEA: u8 = 36;
pub(crate) const POCKETS: u8 = 37;

pub(in crate::scene) fn duration(kind: u8) -> Option<f32> {
    match kind {
        PHOTO => Some(19.),
        SIDE => Some(8.),
        TELECINE | POCKETS => Some(12.),
        TRASH | ROARING | ROOM | GREEN_TEA => Some(13.),
        UNWORTHY => Some(20.),
        TRACES => Some(14.),
        _ => None,
    }
}

pub(in crate::scene) struct Artwork {
    kind: u8,
    backdrop: Option<Painting>,
    station: Option<Painting>,
    prints: Option<posters::Stack>,
    frame: Painting,
}

impl Artwork {
    pub(in crate::scene) fn new(kind: u8, cols: usize, rows: usize) -> Self {
        let backdrop = match kind {
            PHOTO | ROARING | UNWORTHY | TRACES | GREEN_TEA | POCKETS => {
                let mut p = Painting::new(cols, rows);
                match kind {
                    PHOTO => interiors::station(&mut p),
                    ROARING => city::pavement(&mut p),
                    UNWORTHY => second::typewriter_background(&mut p),
                    TRACES => second::dry_ground(&mut p),
                    GREEN_TEA => tea::tea_background(&mut p),
                    POCKETS => park::park_background(&mut p),
                    _ => unreachable!(),
                }
                Some(p)
            }
            _ => None,
        };
        let mut art = Self {
            kind,
            prints: (kind == SIDE).then(|| posters::Stack::new(cols, rows)),
            station: (kind == PHOTO).then(|| Painting::new(cols, rows)),
            backdrop,
            frame: Painting::new(cols, rows),
        };
        art.update(0.);
        art
    }

    pub(in crate::scene) fn update(&mut self, time: f32) {
        let time = time.clamp(0., duration(self.kind).unwrap());
        let p = &mut self.frame;
        if let Some(background) = &self.backdrop
            && self.kind != PHOTO
        {
            p.pixels.copy_from_slice(&background.pixels);
        }
        match self.kind {
            PHOTO => {
                let art = self.station.as_mut().unwrap();
                art.pixels
                    .copy_from_slice(&self.backdrop.as_ref().unwrap().pixels);
                interiors::depart(art, time);
                interiors::gallery(p, art, time);
            }
            TRASH => river::river(p, time),
            TELECINE => cinema::take(p, time),
            ROARING => city::overlook_action(p, time),
            SIDE => self.prints.as_ref().unwrap().wall(p, time),
            UNWORTHY => second::typewriter(p, time),
            TRACES => second::grow(p, time),
            ROOM => room::walk(p, time),
            GREEN_TEA => tea::tea(p, time),
            POCKETS => park::park(p, time),
            _ => unreachable!(),
        }
    }

    pub(in crate::scene) fn sample(&self, x: usize, y: usize) -> Sample {
        let color = self.frame.pixels[y * self.frame.cols + x];
        let peak = color[0].max(color[1]).max(color[2]).clamp(0., 1.);
        let (lift, rolloff) = match self.kind {
            ROARING | TELECINE => (0.036, 0.028),
            PHOTO | SIDE => (0.026, 0.075),
            UNWORTHY => (0.004, 0.021),
            TRASH => (0.034, 0.085),
            POCKETS => (0.010, 0.036),
            _ => (0.062, 0.065),
        };
        let exposed =
            peak + lift * (1. - (2. * peak - 1.).powi(2)) - rolloff * smooth(0.61, 1., peak);
        let chroma = 1.0 + 0.16 * (1. - smooth(0.57, 0.94, peak));
        let color = color.map(|channel| (exposed - (peak - channel) * chroma).clamp(0., 1.));
        Sample::new(color, Material::Solid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_studies_render_the_same_frame_after_a_seek() {
        for kind in PHOTO..=POCKETS {
            let mut scene = Artwork::new(kind, 102, 60);
            let start = scene.frame.pixels.clone();
            scene.update(4.2);
            let middle = scene.frame.pixels.clone();
            assert!(middle != start, "study {kind} should move");
            scene.update(duration(kind).unwrap());
            scene.update(4.2);
            assert!(
                middle == scene.frame.pixels,
                "study {kind} should seek deterministically"
            );
            scene.update(0.);
            assert!(
                start == scene.frame.pixels,
                "study {kind} should seek to its opening"
            );
        }
    }

    #[test]
    fn the_departure_leaves_the_original_empty_platforms() {
        let mut scene = Artwork::new(PHOTO, 170, 100);
        for t in [0., 9., 12., 16., 17.6] {
            scene.update(t);
            assert!(
                scene.station.as_ref().unwrap().pixels != scene.backdrop.as_ref().unwrap().pixels
            );
        }
        for t in [18.95, 19.] {
            scene.update(t);
            assert!(
                scene.station.as_ref().unwrap().pixels == scene.backdrop.as_ref().unwrap().pixels
            );
        }
    }

    #[test]
    fn slogan_is_visible_before_the_last_posters_drop() {
        let mut scene = Artwork::new(SIDE, 255, 150);
        scene.update(8.);
        let bare = scene.frame.pixels.clone();
        let painted: Vec<_> = bare
            .iter()
            .enumerate()
            .filter(|(_, c)| c[0] > 0.6 && c[1] < 0.28)
            .map(|(i, _)| i)
            .collect();
        assert!(painted.len() > 500);
        for (t, lo, hi) in [
            (0., 0., 0.035),
            (1.6, 0.07, 0.71),
            (3.8, 0.4, 0.97),
            (5.4, 0.975, 1.),
        ] {
            scene.update(t);
            let n = painted
                .iter()
                .filter(|&&i| bare[i] == scene.frame.pixels[i])
                .count();
            let fraction = n as f32 / painted.len() as f32;
            assert!(fraction >= lo && fraction <= hi, "{t}s: {fraction}");
            assert!(scene.frame.pixels != bare);
        }
    }

    #[test]
    fn a_door_passage_repeats_from_the_same_position() {
        let mut scene = Artwork::new(ROOM, 102, 60);
        let start = scene.frame.pixels.clone();
        scene.update(6.5);
        assert!(
            scene.frame.pixels != start,
            "the middle room has different furnishings"
        );
        scene.update(13.);
        assert!(
            scene.frame.pixels == start,
            "the two-room walk loops at thirteen seconds"
        );
    }
}
