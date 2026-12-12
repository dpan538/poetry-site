mod glyph;
#[cfg(test)]
#[path = "../plate_sources.rs"]
mod plate_sources;
mod scene;

use glyph::{CHARS, Cell, Encoder};
use scene::Scene;
use std::{
    cell::{Cell as Flag, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};
fn context(canvas: &HtmlCanvasElement) -> Result<CanvasRenderingContext2d, JsValue> {
    canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("Canvas 2D unavailable"))?
        .dyn_into()
        .map_err(Into::into)
}
fn css(color: scene::Color) -> String {
    format!(
        "rgb({},{},{})",
        (color[0] * 255.) as u8,
        (color[1] * 255.) as u8,
        (color[2] * 255.) as u8
    )
}
// A small coverage atlas tinted with the original per-cell ink. Quantising
// both hue and brightness used to erase fine modelling on faces and glass.
struct DotBuffer {
    width: usize,
    pitch: usize,
    masks: [Vec<u16>; 4],
    ramps: Vec<Vec<u16>>,
    split_dots: bool,
    previous_ink: Vec<[u8; 4]>,
    bytes: Vec<u8>,
}
impl DotBuffer {
    fn disc(pitch: usize, radius: f32, gain: impl Fn(f32) -> f32) -> Vec<u16> {
        let mut mask = Vec::with_capacity(pitch * pitch);
        for j in 0..pitch {
            for i in 0..pitch {
                let mut hits = 0;
                for u in 0..8 {
                    for v in 0..8 {
                        let x = (i as f32 + (u as f32 + 0.5) / 8.) / pitch as f32 - 0.5;
                        let y = (j as f32 + (v as f32 + 0.5) / 8.) / pitch as f32 - 0.5;
                        if x * x + y * y < radius * radius {
                            hits += 1;
                        }
                    }
                }
                mask.push((gain(hits as f32 / 64.) * 256.) as u16);
            }
        }
        mask
    }

    // One printed dot spans four independent ink samples. Store its quadrants
    // separately so fine strokes survive even when the dot itself is subpixel.
    fn open_dots(cols: usize, rows: usize, width: u32) -> Self {
        let density = 2. * width as f32 / cols as f32;
        let pitch = if density <= 2.15 {
            1
        } else {
            ((width as usize + cols / 2) / cols).clamp(2, 4)
        };
        // Suppress the periodic carrier near Nyquist, without softening edges.
        let t = ((density - 2.15) / 1.75).clamp(0., 1.);
        let contrast = t * t * (3. - 2. * t);
        let mut ramps = Vec::with_capacity(256 * 4);
        for k in 0..256 {
            let level = k as f32 / 255.;
            let radius = (0.008 + 0.25 * level).sqrt().min(0.5);
            let gain = (0.54 + 0.53 * level.sqrt()).min(1.) / level.max(1. / 255.);
            let bounce = 0.09 + 0.26 * level * level;
            let mean = std::f32::consts::PI * radius * radius;
            let disc = Self::disc(pitch * 2, radius, |a| {
                bounce + (mean + (a - mean) * contrast) * (gain - bounce)
            });
            for q in 0..4 {
                let mut quadrant = Vec::with_capacity(pitch * pitch);
                for y in 0..pitch {
                    let i = (q / 2 * pitch + y) * 2 * pitch + q % 2 * pitch;
                    quadrant.extend_from_slice(&disc[i..i + pitch]);
                }
                ramps.push(quadrant);
            }
        }
        let masks = [0, 40, 116, 224].map(|level| {
            ramps[4 * level]
                .iter()
                .map(|&v| (v as usize * level / 255) as u16)
                .collect()
        });
        Self {
            width: cols * pitch,
            pitch,
            masks,
            ramps,
            split_dots: true,
            previous_ink: vec![[255; 4]; cols * rows],
            bytes: vec![255; cols * rows * pitch * pitch * 4],
        }
    }

    fn new(cols: usize, rows: usize, width: u32) -> Self {
        let pitch = ((width as usize + cols / 2) / cols).clamp(3, 5);
        let masks = std::array::from_fn(|g| {
            let r = [0., 0.27, 0.38, 0.48][g];
            Self::disc(pitch, r, |coverage| {
                // Match the mean coverage across glyphs so crossing a
                // size threshold cannot cut bands into a light gradient.
                [0., 0.69, 0.53, 0.45][g] + coverage * [0., 0.94, 0.83, 0.632][g]
            })
        });
        Self {
            // Blend adjacent glyph coverages for the RGB canvas.
            // Text export retains the original four discrete characters.
            split_dots: false,
            ramps: (0..256)
                .map(|level| {
                    let t = ((level as f32 / 255. - 0.10) / 0.38).clamp(0., 2.);
                    let lo = 1 + (t as usize).min(1);
                    let u = t - (lo - 1) as f32;
                    masks[lo]
                        .iter()
                        .zip(&masks[lo + 1])
                        .map(|(&a, &b)| (a as f32 * (1. - u) + b as f32 * u).round() as u16)
                        .collect()
                })
                .collect(),
            previous_ink: vec![[255; 4]; cols * rows],
            width: cols * pitch,
            pitch,
            masks,
            bytes: vec![255; cols * rows * pitch * pitch * 4],
        }
    }
    // When the display resolves only about two pixels per dot, scaling a
    // high-contrast stamp produces broad moiré bands on the bare walls.
    // Attenuate only the dot carrier, preserving its mean and the scene edges.
    fn filter_subpixel_dots(&mut self, pixels_per_cell: f32) {
        let detail = ((pixels_per_cell - 2.15) / 1.65).clamp(0., 1.);
        for ramp in &mut self.ramps {
            let mean = ramp.iter().map(|&v| v as f32).sum::<f32>() / ramp.len() as f32;
            for k in ramp {
                *k = (mean + (*k as f32 - mean) * (0.045 + 0.41 * detail)).round() as u16;
            }
        }
    }

    fn stamp(&mut self, x: usize, y: usize, glyph: u8, color: scene::Color) {
        let rgb = color.map(|v| (v * 255. + 0.5) as u32);
        let key = [rgb[0] as u8, rgb[1] as u8, rgb[2] as u8, glyph];
        let old = &mut self.previous_ink[y * (self.width / self.pitch) + x];
        if *old == key {
            return;
        }
        *old = key;
        let level = rgb[0].max(rgb[1]).max(rgb[2]).min(255) as usize;
        let mask = if self.split_dots {
            // Keep the faintest inks continuous in dark stone and glass.
            &self.ramps[4 * level + 2 * (y & 1) + (x & 1)]
        } else if glyph == 0 {
            &self.masks[0]
        } else {
            &self.ramps[level]
        };
        for j in 0..self.pitch {
            let start = ((y * self.pitch + j) * self.width + x * self.pitch) * 4;
            let row = &mut self.bytes[start..start + self.pitch * 4];
            for (i, pixel) in row.chunks_exact_mut(4).enumerate() {
                let k = mask[j * self.pitch + i] as u32;
                for ch in 0..3 {
                    pixel[ch] = ((rgb[ch] * k) >> 8).min(255) as u8;
                }
            }
        }
    }
}
struct Renderer {
    ctx: CanvasRenderingContext2d,
    atlas: HtmlCanvasElement,
    scene: Scene,
    encoder: Encoder,
    previous: Vec<Cell>,
    frame: Vec<Cell>,
    counts: [u32; 4],
    entrance: bool,
    x_edges: Vec<u32>,
    y_edges: Vec<u32>,
    slot_w: u32,
    slot_h: u32,
    dots: Option<DotBuffer>,
}
impl Renderer {
    fn new(
        canvas: HtmlCanvasElement,
        kind: u8,
        narrow: bool,
        pixels: &[u8],
    ) -> Result<Self, JsValue> {
        let fine_dots = scene::uses_fine_dots(kind);
        let (cols, rows) = match (kind, narrow) {
            (scene::SHADOW, true) => (68, 40),
            (scene::SHADOW, false) => (102, 60),
            (scene::BORING_CLOUDS, true) => (102, 60),
            (scene::BORING_CLOUDS | scene::COTTAGE, false) => (153, 90),
            (scene::COTTAGE, true) => (119, 70),
            (scene::MANIFESTO | scene::DANCING_CHILDREN | scene::UMBRELLA, true) => (102, 60),
            (scene::MANIFESTO | scene::DANCING_CHILDREN | scene::UMBRELLA, false) => (136, 80),
            (scene::THERMOS | scene::WHITE_TREE | scene::FEATHER | scene::BLACK_PAINT, true) => {
                (85, 50)
            }
            (scene::THERMOS | scene::WHITE_TREE | scene::FEATHER | scene::BLACK_PAINT, false) => {
                (119, 70)
            }
            (scene::SNOWY_COUNTY, _) => (816, 480),
            (_, _) if scene::uses_open_dots(kind) => (646, 380),
            (38 | 41, true) if scene::is_seventh_batch(kind) => (459, 270),
            (38 | 41, false) if scene::is_seventh_batch(kind) => (765, 450),
            (_, true) if scene::is_seventh_batch(kind) => (391, 230),
            (_, false) if scene::is_seventh_batch(kind) => (612, 360),
            (scene::sixth::ROOM, true) => (391, 230),
            (scene::sixth::ROOM, false) => (612, 360),
            (_, true) if fine_dots => (340, 200),
            (_, false) if fine_dots => (510, 300),
            (_, true) if scene::is_fourth_batch(kind) => (102, 60),
            (_, false) if scene::is_fourth_batch(kind) => (136, 80),
            (5, true) => (119, 70),
            (5, false) => (204, 120),
            (_, true) => (136, 80),
            (_, false) => (255, 150),
        };
        let scene = Scene::new(kind, cols, rows, pixels);
        let mut encoder = Encoder::new(&scene.palette, cols);
        if fine_dots {
            encoder = encoder.with_clean_inks();
        } else if scene::is_illustration(kind) {
            encoder = encoder.with_illustration_inks();
        } else if (scene::is_poem_study(kind) && kind != scene::CUBE)
            || scene::is_fourth_batch(kind)
        {
            // A full-size dot is conspicuous on these coarser grids. Leave
            // enough dither for gradients without breaking up thin edges.
            encoder = encoder.with_dither_strength(0.48);
        }
        let dpr = web_sys::window()
            .map(|w| w.device_pixel_ratio())
            .unwrap_or(1.);
        let css_width = canvas
            .client_width()
            .max(
                canvas
                    .parent_element()
                    .map(|e| e.client_width())
                    .unwrap_or(0),
            )
            .max(1) as f64;
        let width = (css_width * dpr).round() as u32;
        let height = (width as f64 * rows as f64 / cols as f64).round() as u32;
        // Whole glyphs avoid changing dot size every few columns at fractional DPR.
        let dots = fine_dots.then(|| {
            if scene::uses_open_dots(kind) {
                return DotBuffer::open_dots(cols, rows, width);
            }
            let mut buffer = DotBuffer::new(cols, rows, width);
            if kind == scene::sixth::ROOM || scene::is_seventh_batch(kind) {
                buffer.filter_subpixel_dots(width as f32 / cols as f32);
            }
            buffer
        });
        let (width, height) = dots.as_ref().map_or((width, height), |d| {
            (d.width as u32, (rows * d.pitch) as u32)
        });
        canvas.set_width(width);
        canvas.set_height(height);
        let cell_w = width as f64 / cols as f64;
        let cell_h = height as f64 / rows as f64;
        let slot_w = cell_w.ceil() as u32;
        let slot_h = cell_h.ceil() as u32;
        let x_edges = (0..=cols)
            .map(|x| (x as f64 * cell_w).round() as u32)
            .collect();
        let y_edges = (0..=rows)
            .map(|y| (y as f64 * cell_h).round() as u32)
            .collect();
        let ctx = context(&canvas)?;
        ctx.set_image_smoothing_enabled(false);
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or_else(|| JsValue::from_str("Missing document"))?;
        let atlas = document
            .create_element("canvas")?
            .dyn_into::<HtmlCanvasElement>()?;
        atlas.set_width(CHARS.len() as u32 * slot_w);
        atlas.set_height(scene.palette.len() as u32 * slot_h);
        let ac = context(&atlas)?;
        ac.set_fill_style_str(&css(scene.ground));
        ac.fill_rect(0., 0., atlas.width() as f64, atlas.height() as f64);
        ac.set_font(&format!(
            "{}px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace",
            cell_w / 0.6
        ));
        ac.set_text_align("center");
        ac.set_text_baseline("middle");
        let glyphs = CHARS.map(|glyph| glyph.to_string());
        for (ink, color) in scene.palette.iter().enumerate() {
            ac.set_fill_style_str(&css(*color));
            for (glyph, character) in glyphs.iter().enumerate().skip(1) {
                let (x, y) = ((glyph as u32 * slot_w) as f64, (ink as u32 * slot_h) as f64);
                if fine_dots {
                    let dots = dots.as_ref().unwrap();
                    for j in 0..dots.pitch {
                        for i in 0..dots.pitch {
                            let gain = dots.masks[glyph][j * dots.pitch + i] as f32 / 256.;
                            ac.set_fill_style_str(&css(color.map(|ch| (ch * gain).min(1.))));
                            ac.fill_rect(x + i as f64, y + j as f64, 1., 1.);
                        }
                    }
                } else {
                    ac.save();
                    ac.begin_path();
                    ac.rect(x, y, slot_w as f64, slot_h as f64);
                    ac.clip();
                    ac.fill_text(character, x + slot_w as f64 / 2., y + slot_h as f64 / 2.)?;
                    ac.restore();
                }
            }
        }
        ctx.set_fill_style_str(&css(scene.ground));
        ctx.fill_rect(0., 0., canvas.width() as f64, canvas.height() as f64);
        Ok(Self {
            ctx,
            atlas,
            scene,
            encoder,
            previous: vec![
                Cell {
                    glyph: 255,
                    ink: 255
                };
                cols * rows
            ],
            frame: vec![Cell::default(); cols * rows],
            counts: [0; 4],
            entrance: kind != scene::WHITE_TREE && !scene::is_fourth_batch(kind) && !fine_dots,
            x_edges,
            y_edges,
            slot_w,
            slot_h,
            dots,
        })
    }
    fn draw(&mut self, t: f32) -> Result<(), JsValue> {
        self.scene.prepare(t);
        let settle = if self.entrance {
            (1. - t / 1.2).max(0.)
        } else {
            0.
        };
        self.counts.fill(0);
        for y in 0..self.scene.rows {
            for x in 0..self.scene.cols {
                let mut sample = self.scene.sample(x, y, t);
                if settle > 0. {
                    let stagger = ((x * 13 + y * 7) % 31) as f32 / 31.;
                    sample.opacity *= 1. - settle.powi(2) * (0.6 + stagger * 0.4);
                }
                let at = y * self.scene.cols + x;
                if let Some(dots) = &mut self.dots {
                    let glyph = Encoder::dot_glyph(sample);
                    self.frame[at].glyph = glyph;
                    self.counts[glyph as usize] += 1;
                    dots.stamp(x, y, glyph, sample.color);
                    continue;
                }
                let cell = self.encoder.encode(sample, x, y);
                self.frame[at] = cell;
                self.counts[cell.glyph as usize] += 1;
                if self.previous[at] == cell {
                    continue;
                }
                self.previous[at] = cell;
                let dx = self.x_edges[x];
                let dy = self.y_edges[y];
                let dw = self.x_edges[x + 1] - dx;
                let dh = self.y_edges[y + 1] - dy;
                if dw == 0 || dh == 0 {
                    continue;
                }
                let (offset_x, offset_y) = ((self.slot_w - dw) / 2, (self.slot_h - dh) / 2);
                // Copy whole device pixels, without resizing the full Canvas
                // texture in CSS. Fractional resampling used to create moire.
                self.ctx
                    .draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                        &self.atlas,
                        (cell.glyph as u32 * self.slot_w + offset_x) as f64,
                        (cell.ink as u32 * self.slot_h + offset_y) as f64,
                        dw as f64,
                        dh as f64,
                        dx as f64,
                        dy as f64,
                        dw as f64,
                        dh as f64,
                    )?;
            }
        }
        if let Some(dots) = &self.dots {
            let frame = web_sys::ImageData::new_with_u8_clamped_array(
                wasm_bindgen::Clamped(&dots.bytes),
                dots.width as u32,
            )?;
            self.ctx.put_image_data(&frame, 0., 0.)?;
        }
        Ok(())
    }
}
type Frame = Closure<dyn FnMut(f64)>;
fn playback_time(seconds: f32, duration: Option<f32>, looping: bool) -> f32 {
    match duration {
        Some(end) if looping => seconds.rem_euclid(end),
        Some(end) => seconds.min(end),
        None => seconds,
    }
}

struct Player {
    renderer: RefCell<Renderer>,
    elapsed: Flag<f32>,
    duration: Option<f32>,
    looping: bool,
    paused: Flag<bool>,
    last: Flag<Option<f64>>,
    frame_carry: Option<(u8, Flag<f64>)>,
    pending: Flag<Option<i32>>,
    callback: RefCell<Option<Frame>>,
}
impl Player {
    fn limit(&self, seconds: f32) -> f32 {
        seconds.clamp(0., self.duration.unwrap_or(f32::INFINITY))
    }
    fn finished(&self) -> bool {
        !self.looping && self.duration.is_some_and(|end| self.elapsed.get() >= end)
    }
    fn request(&self) {
        if self.paused.get() || self.pending.get().is_some() {
            return;
        }
        if let (Some(w), Some(cb)) = (web_sys::window(), self.callback.borrow().as_ref()) {
            self.pending
                .set(w.request_animation_frame(cb.as_ref().unchecked_ref()).ok());
        }
    }
    fn pause(&self) {
        self.paused.set(true);
        self.last.set(None);
        if let (Some(w), Some(id)) = (web_sys::window(), self.pending.take()) {
            let _ = w.cancel_animation_frame(id);
        }
    }
    fn tick(&self, now: f64) {
        self.pending.set(None);
        if self.paused.get() {
            return;
        }
        let last = self.last.get().unwrap_or(now);
        if self.last.get().is_none() {
            self.last.set(Some(now));
        }
        let dt = now - last;
        let draw = if let Some((fps, carry)) = &self.frame_carry {
            let frame = 1000. / f64::from(*fps);
            // On a 60 Hz display a rounded timestamp can be just shy of two
            // refreshes. Keep the signed remainder rather than skipping a vsync.
            let elapsed = dt + carry.get();
            let slack = if *fps == 30 { 0.65 } else { 0. };
            let intervals = ((elapsed + slack) / frame).floor();
            let ready = intervals >= 1.;
            if ready {
                carry.set(if dt < 500. {
                    elapsed - intervals * frame
                } else {
                    0.
                });
            }
            ready
        } else {
            dt >= 1000. / 15.
        };
        if draw {
            self.last.set(Some(now));
            if dt < 500. {
                self.elapsed.set(playback_time(
                    self.elapsed.get() + dt as f32 / 1000.,
                    self.duration,
                    self.looping,
                ));
            }
            let _ = self.renderer.borrow_mut().draw(self.elapsed.get());
        }
        if self.finished() {
            self.pause();
        } else {
            self.request();
        }
    }
}
#[wasm_bindgen]
pub struct SceneStudy {
    player: Rc<Player>,
}

impl SceneStudy {
    fn create(
        canvas: HtmlCanvasElement,
        kind: u8,
        narrow: bool,
        plate: &[u8],
        start_time: Option<f32>,
        looping: bool,
    ) -> Result<Self, JsValue> {
        if !scene::is_study(kind) {
            return Err(JsValue::from_str("Unknown study"));
        }
        let expected = scene::plate_len(kind);
        let pixels = if expected == 0 {
            Vec::new()
        } else {
            miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(plate, expected)
                .map_err(|_| JsValue::from_str("Could not decode the scene image"))?
        };
        if pixels.len() != expected {
            return Err(JsValue::from_str("Invalid scene image length"));
        }
        let mut renderer = Renderer::new(canvas, kind, narrow, &pixels)?;
        let elapsed = start_time.unwrap_or(0.);
        renderer.entrance &= start_time.is_none();
        renderer.draw(elapsed)?;
        let player = Rc::new(Player {
            renderer: RefCell::new(renderer),
            elapsed: Flag::new(elapsed),
            duration: scene::duration(kind),
            looping,
            paused: Flag::new(true),
            last: Flag::new(None),
            frame_carry: scene::uses_fine_dots(kind)
                .then(|| (if kind == 48 { 30 } else { 24 }, Flag::new(0.))),
            pending: Flag::new(None),
            callback: RefCell::new(None),
        });
        let weak = Rc::downgrade(&player);
        *player.callback.borrow_mut() = Some(Closure::new(move |now| {
            if let Some(p) = weak.upgrade() {
                p.tick(now)
            }
        }));
        Ok(Self { player })
    }
}

#[wasm_bindgen]
impl SceneStudy {
    #[wasm_bindgen(constructor)]
    pub fn new(
        canvas: HtmlCanvasElement,
        kind: u8,
        narrow: bool,
        plate: &[u8],
    ) -> Result<Self, JsValue> {
        Self::create(canvas, kind, narrow, plate, None, false)
    }
    pub fn new_looping(
        canvas: HtmlCanvasElement,
        kind: u8,
        narrow: bool,
        plate: &[u8],
    ) -> Result<Self, JsValue> {
        Self::create(canvas, kind, narrow, plate, None, true)
    }
    pub fn play(&self) {
        if self.player.finished() {
            return;
        }
        self.player.paused.set(false);
        self.player.last.set(None);
        self.player.request();
    }
    pub fn pause(&self) {
        self.player.pause();
    }
    pub fn seek(&self, t: f32) -> Result<(), JsValue> {
        if !t.is_finite() {
            return Err(JsValue::from_str("Invalid time"));
        }
        self.player.elapsed.set(self.player.limit(t));
        self.player.last.set(None);
        let mut r = self.player.renderer.borrow_mut();
        r.entrance = false;
        r.draw(self.player.elapsed.get())
    }
    pub fn elapsed(&self) -> f32 {
        self.player.elapsed.get()
    }
    pub fn frame_rate(&self) -> u8 {
        self.player.frame_carry.as_ref().map_or(15, |(fps, _)| *fps)
    }
    pub fn duration(&self) -> Option<f32> {
        self.player.duration
    }
    pub fn stats(&self) -> String {
        format!("{:?}", self.player.renderer.borrow().counts)
    }
    pub fn columns(&self) -> usize {
        self.player.renderer.borrow().scene.cols
    }
    pub fn rows(&self) -> usize {
        self.player.renderer.borrow().scene.rows
    }
    pub fn ascii(&self) -> String {
        let r = self.player.renderer.borrow();
        let mut out = String::with_capacity(r.frame.len() * 2);
        for row in r.frame.chunks(r.scene.cols) {
            for c in row {
                out.push(CHARS[c.glyph as usize]);
            }
            out.push('\n');
        }
        out
    }
    pub fn atlas(&self, target: HtmlCanvasElement) -> Result<(), JsValue> {
        let r = self.player.renderer.borrow();
        target.set_width(r.atlas.width());
        target.set_height(r.atlas.height());
        let ctx = context(&target)?;
        ctx.set_image_smoothing_enabled(false);
        ctx.draw_image_with_html_canvas_element(&r.atlas, 0., 0.)
    }
    pub fn palette(&self) -> String {
        self.player
            .renderer
            .borrow()
            .scene
            .palette
            .iter()
            .copied()
            .map(css)
            .collect::<Vec<_>>()
            .join(";")
    }
}
impl Drop for SceneStudy {
    fn drop(&mut self) {
        self.player.pause();
    }
}

fn published_kind(slug: &str) -> Option<u8> {
    match slug {
        "homeward-bridge" => Some(0),
        "sleeping-courtyard" => Some(4),
        "iron-shrine" => Some(5),
        "shadow" => Some(scene::SHADOW),
        "cube" => Some(scene::CUBE),
        "thermos" => Some(scene::THERMOS),
        "manifesto" => Some(scene::MANIFESTO),
        "the-white-tree" => Some(scene::WHITE_TREE),
        "dancing-children" => Some(scene::DANCING_CHILDREN),
        "feather" => Some(scene::FEATHER),
        "black-paint" => Some(scene::BLACK_PAINT),
        "boring-clouds" => Some(scene::BORING_CLOUDS),
        "umbrella" => Some(scene::UMBRELLA),
        "cottage" => Some(scene::COTTAGE),
        "coin" => Some(scene::COIN),
        "flying-away" => Some(scene::FLYING_AWAY),
        "stone-frog" => Some(scene::STONE_FROG),
        "milk-cow-cat" => Some(scene::MILK_COW_CAT),
        "missing" => Some(scene::MISSING),
        "after-snow" => Some(scene::AFTER_SNOW),
        "just-a-sign" => Some(scene::JUST_A_SIGN),
        "ears" => Some(scene::EARS),
        "candle" => Some(scene::CANDLE),
        "photo" => Some(scene::sixth::PHOTO),
        "trash" => Some(scene::sixth::TRASH),
        "telecine" => Some(scene::sixth::TELECINE),
        "roaring" => Some(scene::sixth::ROARING),
        "side" => Some(scene::sixth::SIDE),
        "unworthy" => Some(scene::sixth::UNWORTHY),
        "traces-of-healing" => Some(scene::sixth::TRACES),
        "room" => Some(scene::sixth::ROOM),
        "green-tea" => Some(scene::sixth::GREEN_TEA),
        "pockets" => Some(scene::sixth::POCKETS),
        "third-three" => Some(38),
        "the-wrapper" => Some(39),
        "window" => Some(40),
        "breakfast" => Some(41),
        "feet" => Some(42),
        "the-only" => Some(43),
        "early-spring" => Some(44),
        "siren" => Some(45),
        "how" => Some(46),
        "winter" => Some(47),
        "tourist" => Some(48),
        "river" => Some(49),
        "ghost" => Some(50),
        "afternoon-nap" => Some(51),
        "urban-monologue" => Some(52),
        "synesthesia" => Some(53),
        "join-us" => Some(54),
        "hope" => Some(55),
        "washing" => Some(56),
        "young-blood" => Some(57),
        "night-light" => Some(58),
        "in-the-sunlight" => Some(59),
        "breathe-away" => Some(60),
        "yellow" => Some(61),
        "snowy-county" => Some(62),
        "wandering" => Some(63),
        "today" => Some(64),
        "behind-my-mind" => Some(65),
        "farewell" => Some(66),
        "end-for-the-end" => Some(67),
        "observer-supper" => Some(68),
        "silver-lake" => Some(69),
        _ => None,
    }
}

/// Stable publication identifiers exclude the withdrawn study 03.
#[wasm_bindgen]
pub fn mount_atmosphere(
    canvas: HtmlCanvasElement,
    slug: &str,
    plate: &[u8],
) -> Result<SceneStudy, JsValue> {
    let kind = published_kind(slug)
        .ok_or_else(|| JsValue::from_str("Unknown published MANIFOLD atmosphere"))?;
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("Missing window"))?;
    let narrow = if scene::uses_fine_dots(kind) {
        canvas.client_width() < 510
    } else {
        window
            .match_media("(max-width: 700px)")?
            .is_some_and(|m| m.matches())
    };
    let reduced = window
        .match_media("(prefers-reduced-motion: reduce)")?
        .is_some_and(|m| m.matches());
    let start_time = if reduced {
        Some(match kind {
            scene::SHADOW => 14.,
            scene::CUBE => 18.,
            scene::THERMOS => 2.,
            scene::MANIFESTO => 4.,
            scene::WHITE_TREE | scene::FEATHER => 5.,
            scene::DANCING_CHILDREN => 8.,
            scene::BLACK_PAINT => 7.,
            scene::BORING_CLOUDS | scene::FLYING_AWAY => 2.,
            scene::UMBRELLA => 8.,
            scene::COTTAGE => 6.,
            scene::COIN => 0.3,
            scene::STONE_FROG | scene::CANDLE => 5.,
            scene::MILK_COW_CAT => 5.1,
            scene::MISSING => 5.3,
            scene::AFTER_SNOW => 9.5,
            scene::JUST_A_SIGN | scene::EARS => 5.4,
            scene::sixth::PHOTO => 7.5,
            scene::sixth::TRASH => 5.6,
            scene::sixth::TELECINE => 8.7,
            scene::sixth::ROARING => 4.9,
            scene::sixth::SIDE => 7.2,
            scene::sixth::UNWORTHY => 19.6,
            scene::sixth::TRACES => 12.8,
            scene::sixth::ROOM => 8.5,
            scene::sixth::GREEN_TEA => 9.4,
            scene::sixth::POCKETS => 6.52,
            38 => 10.3,
            39 => 7.45,
            40 => 14.4,
            41 => 8.6,
            42 => 6.3,
            43 => 8.5,
            44 => 18.6,
            45 => 7.1,
            46 => 8.2,
            47 => 11.4,
            48 => 11.6,
            49 => 10.0,
            50 => 13.5,
            51 => 6.4,
            52 => 11.9,
            53 => 7.3,
            54 => 9.7,
            55 => 11.9,
            56 => 7.6,
            57 => 9.4,
            58 => 9.1,
            59 => 3.2,
            60 => 3.59,
            61 => 13.36,
            62 => 9.8,
            63 => 4.66,
            64 => 6.12,
            65 => 7.47,
            66 => 6.4,
            67 => 10.7,
            68 => 8.2,
            69 => 14.95,
            _ => 0.,
        })
    } else {
        None
    };
    let animation = SceneStudy::create(
        canvas,
        kind,
        narrow,
        plate,
        start_time,
        kind == scene::sixth::ROOM,
    )?;
    if !reduced {
        animation.play();
    }
    Ok(animation)
}

#[cfg(test)]
mod publication_tests {
    use super::{playback_time, published_kind, scene};

    #[test]
    fn only_looping_playback_wraps_at_the_end() {
        let duration = scene::duration(scene::JUST_A_SIGN);
        assert_eq!(playback_time(12., duration, true), 0.);
        assert_eq!(playback_time(12.25, duration, true), 0.25);
        assert_eq!(playback_time(12.25, duration, false), 12.);
        assert_eq!(playback_time(12.25, None, true), 12.25);
    }

    #[test]
    fn open_dots_keep_four_inks_without_a_checkerboard_at_phone_widths() {
        for width in [339, 679] {
            let mut dots = super::DotBuffer::open_dots(646, 2, width);
            assert_eq!(dots.pitch, 1);
            for quadrants in dots.ramps.chunks_exact(4) {
                assert!(quadrants.iter().all(|q| *q == quadrants[0]));
            }
            dots.stamp(0, 0, 3, [0.8, 0., 0.]);
            dots.stamp(1, 0, 3, [0., 0.8, 0.]);
            dots.stamp(0, 1, 3, [0., 0., 0.8]);
            dots.stamp(1, 1, 0, [0.03; 3]);
            let stride = dots.width * 4;
            assert!(dots.bytes[0] > 128 && dots.bytes[5] > 128 && dots.bytes[stride + 2] > 128);
            assert!((1..32).contains(&dots.bytes[stride + 4]));
        }
        let standard = super::DotBuffer::open_dots(646, 2, 954);
        assert!(standard.ramps[4 * 160][0] < standard.ramps[4 * 160][3]);
        let desktop = super::DotBuffer::open_dots(646, 2, 1938);
        let quadrants = &desktop.ramps[4 * 160..4 * 161];
        assert!(quadrants[0][0] < quadrants[0][8]);
        assert_eq!(quadrants[0][8], quadrants[3][0]);
    }

    #[test]
    fn published_plates_match_the_renderer_pixel_layout() {
        let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sources");
        for source in crate::plate_sources::SOURCES {
            let kind = published_kind(source.slug).expect("published plate");
            let pixels = source.pixels(&sources).unwrap();
            assert_eq!(pixels.len(), scene::plate_len(kind), "{}", source.slug);
        }
    }

    #[test]
    fn only_approved_studies_have_publication_ids() {
        for (slug, kind) in [
            ("homeward-bridge", 0),
            ("sleeping-courtyard", 4),
            ("iron-shrine", 5),
            ("shadow", scene::SHADOW),
            ("cube", scene::CUBE),
            ("thermos", scene::THERMOS),
            ("manifesto", scene::MANIFESTO),
            ("the-white-tree", scene::WHITE_TREE),
            ("dancing-children", scene::DANCING_CHILDREN),
            ("feather", scene::FEATHER),
            ("black-paint", scene::BLACK_PAINT),
            ("boring-clouds", scene::BORING_CLOUDS),
            ("umbrella", scene::UMBRELLA),
            ("cottage", scene::COTTAGE),
            ("coin", scene::COIN),
            ("flying-away", scene::FLYING_AWAY),
            ("stone-frog", scene::STONE_FROG),
            ("milk-cow-cat", scene::MILK_COW_CAT),
            ("missing", scene::MISSING),
            ("after-snow", scene::AFTER_SNOW),
            ("just-a-sign", scene::JUST_A_SIGN),
            ("ears", scene::EARS),
            ("candle", scene::CANDLE),
            ("photo", scene::sixth::PHOTO),
            ("trash", scene::sixth::TRASH),
            ("telecine", scene::sixth::TELECINE),
            ("roaring", scene::sixth::ROARING),
            ("side", scene::sixth::SIDE),
            ("unworthy", scene::sixth::UNWORTHY),
            ("traces-of-healing", scene::sixth::TRACES),
            ("room", scene::sixth::ROOM),
            ("green-tea", scene::sixth::GREEN_TEA),
            ("pockets", scene::sixth::POCKETS),
            ("third-three", 38),
            ("the-wrapper", 39),
            ("window", 40),
            ("breakfast", 41),
            ("feet", 42),
            ("the-only", 43),
            ("early-spring", 44),
            ("siren", 45),
            ("how", 46),
            ("winter", 47),
            ("tourist", 48),
            ("river", 49),
            ("ghost", 50),
            ("afternoon-nap", 51),
            ("urban-monologue", 52),
            ("synesthesia", 53),
            ("join-us", 54),
            ("hope", 55),
            ("washing", 56),
            ("young-blood", 57),
            ("night-light", 58),
            ("in-the-sunlight", 59),
            ("breathe-away", 60),
            ("yellow", 61),
            ("snowy-county", 62),
            ("wandering", 63),
            ("today", 64),
            ("behind-my-mind", 65),
            ("farewell", 66),
            ("end-for-the-end", 67),
            ("observer-supper", 68),
            ("silver-lake", 69),
        ] {
            assert_eq!(published_kind(slug), Some(kind));
            let plates = crate::plate_sources::SOURCES
                .iter()
                .filter(|source| source.slug == slug)
                .count();
            assert_eq!(plates, usize::from(scene::plate_len(kind) > 0), "{slug}");
        }
        for unknown in ["03", "withdrawn", "unknown"] {
            assert_eq!(published_kind(unknown), None);
        }
    }
}
