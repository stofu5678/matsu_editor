//! The dialogs have room for a language whose texts are longer than the English ones (ADR-0036, stage 5).
//!
//! The test opens the dialogs in a window, with English texts whose words are 40 % longer
//! (`matsu_i18n::long_texts`), and looks at where every letter was drawn: GPUI gives a drawn frame to the renderer of
//! a headless window, and [`Letters`] is one that only writes down the places.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use gpui::{
    AnyWindowHandle, AppContext as _, AtlasKey, AtlasTextureId, AtlasTextureKind, AtlasTile,
    Bounds, Context, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, HeadlessAppContext,
    LineLayout, NoopTextSystem, Pixels, PlatformAtlas, PlatformHeadlessRenderer,
    PlatformTextSystem, Point, RenderGlyphParams, Scene, ShapedGlyph, ShapedRun, Size,
    TestAppContext, TextRenderingMode, TileId, Window, div, point, prelude::*, px, size,
};
use matsu_commands::keymap::KeyMap;
use matsu_core::ai_send::{PreviewLimits, preview_range};
use matsu_core::buffer::{Document, Pos};
use matsu_i18n::{Key, Language, key};

use crate::column_width::widest_word;
use crate::common_settings::{CommonSettingsDialog, Page, tests as common};
use crate::view::EditorView;

/// How much wider the letters are here than on average: the fonts differ, and those of macOS are wider.
/// The words of [`LONG`] are a reserve themselves.
static RESERVE: LazyLock<f32> = LazyLock::new(|| if *IS_LONG { 1. } else { 1.08 });

static IS_LONG: LazyLock<bool> =
    LazyLock::new(|| std::env::var(ALONE).is_ok_and(|texts| texts == LONG));

/// How wide a letter is, in em: about what the fonts of the systems have on average, and [`RESERVE`].
fn width_of(letter: char) -> f32 {
    let average = match letter {
        ' ' | 'i' | 'l' | 'j' | 't' | 'f' | 'r' | '.' | ',' | ':' | ';' | '\'' | '|' | '('
        | ')' => 0.32,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.88,
        'A'..='Z' | '&' => 0.68,
        c if c.is_ascii() => 0.55,
        // Latin letters with an accent, and quotation marks
        '\u{80}'..='\u{24f}' | '\u{2010}'..='\u{2022}' => 0.55,
        // these are as wide as they are high in every font
        _ => return 1.0,
    };
    average * *RESERVE
}

/// A text system whose glyphs are the letters themselves, each as large as the place it takes.
struct Wide(NoopTextSystem, Words);

/// The words of every text that was laid out, before it was cut or got a second line.
type Words = Arc<Mutex<HashSet<String>>>;

impl PlatformTextSystem for Wide {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.0.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.0.all_font_names()
    }
    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        self.0.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.0.font_metrics(font_id)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Bounds<f32>> {
        self.0.typographic_bounds(font, glyph)
    }
    fn advance(&self, _: FontId, glyph: GlyphId) -> gpui::Result<Size<f32>> {
        Ok(size(width_of(letter(glyph.0)) * 1000., 0.))
    }
    fn glyph_for_char(&self, _: FontId, ch: char) -> Option<GlyphId> {
        Some(GlyphId(ch as u32))
    }
    fn glyph_raster_bounds(
        &self,
        params: &RenderGlyphParams,
    ) -> gpui::Result<Bounds<DevicePixels>> {
        let letter = letter(params.glyph_id.0);
        if letter == ' ' {
            return Ok(Bounds::default());
        }
        let em = f32::from(params.font_size) * params.scale_factor;
        // from the top of a capital letter to the line below the letters
        Ok(Bounds {
            origin: point(DevicePixels(0), DevicePixels((em * -0.75) as i32)),
            size: size(
                DevicePixels((em * width_of(letter)) as i32),
                DevicePixels((em * 0.95) as i32),
            ),
        })
    }
    fn rasterize_glyph(
        &self,
        _: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        Ok((bounds.size, Vec::new()))
    }
    fn layout_line(&self, text: &str, font_size: Pixels, _: &[FontRun]) -> LineLayout {
        let mut words = self.1.lock().unwrap();
        for word in text.split_whitespace() {
            if !words.contains(word) {
                words.insert(word.to_owned());
            }
        }
        let mut x = px(0.);
        let mut glyphs = Vec::new();
        for (index, c) in text.char_indices() {
            glyphs.push(ShapedGlyph {
                id: GlyphId(c as u32),
                position: point(x, px(0.)),
                index,
                is_emoji: false,
            });
            x += font_size * width_of(c);
        }
        LineLayout {
            width: x,
            runs: vec![ShapedRun {
                font_id: FontId(0),
                glyphs,
            }],
            ..self.0.layout_line(text, font_size, &[])
        }
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font, size)
    }
}

fn letter(glyph: u32) -> char {
    char::from_u32(glyph).unwrap_or('\u{fffd}')
}

/// A letter that was drawn.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    letter: char,
    order: u32,
    place: Bounds<f32>,
    /// What can be seen of the part it is in.
    mask: Bounds<f32>,
}

/// An icon that was drawn, as the arrow of a drop-down list.
#[derive(Clone, Copy, Debug)]
struct Icon {
    place: Bounds<f32>,
    /// What can be seen of the part it is in.
    mask: Bounds<f32>,
}

/// A box that was drawn: a button, a panel, a field.
#[derive(Clone, Copy, Debug)]
struct Frame {
    order: u32,
    /// What is seen of it.
    place: Bounds<f32>,
    /// Its right side, which may be cut.
    right: f32,
    opaque: bool,
}

#[derive(Default)]
struct Picture {
    letters: Vec<Drawn>,
    icons: Vec<Icon>,
    frames: Vec<Frame>,
    size: Size<f32>,
}

/// The renderer and the store of its glyphs: the number of a tile is the letter.
#[derive(Clone, Default)]
struct Letters(Arc<Mutex<Picture>>, Words);

impl PlatformAtlas for Letters {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> gpui::Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> gpui::Result<Option<AtlasTile>> {
        let Some((size, _)) = build()? else {
            return Ok(None);
        };
        let (kind, letter) = match key {
            AtlasKey::Glyph(params) => (AtlasTextureKind::Monochrome, params.glyph_id.0),
            _ => (AtlasTextureKind::Polychrome, 0),
        };
        Ok(Some(AtlasTile {
            texture_id: AtlasTextureId { index: 0, kind },
            tile_id: TileId(letter),
            padding: 0,
            bounds: Bounds {
                origin: Point::default(),
                size,
            },
        }))
    }
    fn remove(&self, _: &AtlasKey) {}
}

impl PlatformHeadlessRenderer for Letters {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> gpui::Result<image::RgbaImage> {
        self.render_scene(scene, size)?;
        Ok(image::RgbaImage::new(1, 1))
    }
    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> gpui::Result<()> {
        let numbers = |b: Bounds<gpui::ScaledPixels>| b.map(|v| v.0);
        // an icon is a sprite too, with no letter
        let is_icon = |s: &&gpui::MonochromeSprite| s.tile.tile_id.0 == 0;
        let sprites = &scene.monochrome_sprites;
        *self.0.lock().unwrap() = Picture {
            letters: sprites
                .iter()
                .filter(|s| !is_icon(s))
                .map(|s| Drawn {
                    letter: letter(s.tile.tile_id.0),
                    order: s.order,
                    place: numbers(s.bounds),
                    mask: numbers(s.content_mask.bounds),
                })
                .collect(),
            icons: sprites
                .iter()
                .filter(is_icon)
                .map(|s| Icon {
                    place: numbers(s.bounds),
                    mask: numbers(s.content_mask.bounds),
                })
                .collect(),
            frames: scene
                .quads
                .iter()
                .map(|q| Frame {
                    order: q.order,
                    place: numbers(q.bounds.intersect(&q.content_mask.bounds)),
                    right: q.bounds.right().0,
                    opaque: q.background.as_solid().is_some_and(|c| c.is_opaque()),
                })
                .collect(),
            size: size.map(|v| v.0 as f32),
        };
        Ok(())
    }
    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        Arc::new(self.clone())
    }
}

impl Drawn {
    fn em(&self) -> f32 {
        self.place.size.height / 0.95
    }

    /// Whether a part of its height is cut.
    fn is_low(&self) -> bool {
        overlap(&self.place, &self.mask).height < self.place.size.height - SLACK
    }
}

fn overlap(a: &Bounds<f32>, b: &Bounds<f32>) -> Size<f32> {
    size(
        a.right().min(b.right()) - a.left().max(b.left()),
        a.bottom().min(b.bottom()) - a.top().max(b.top()),
    )
}

fn text_of(letters: &[Drawn]) -> String {
    letters.iter().map(|l| l.letter).collect()
}

/// The words of a line: a blank is not drawn, but leaves a gap.
fn words_of(line: &[Drawn]) -> Vec<&[Drawn]> {
    line.chunk_by(|a, b| b.place.left() - a.place.right() < a.em() * 0.2)
        .collect()
}

/// Less than this is not seen (in pixels of the screen, of which the tests have two for one of ours).
const SLACK: f32 = 3.;

impl Picture {
    /// The letters that nothing lies on.
    fn seen(&self) -> Vec<Drawn> {
        let covered = |l: &Drawn| {
            self.frames
                .iter()
                .any(|f| f.opaque && f.order > l.order && f.place.contains(&l.place.center()))
        };
        self.letters
            .iter()
            .filter(|l| !covered(l))
            .copied()
            .collect()
    }

    /// The letters as lines of text: what stands beside each other without a gap.
    fn lines(&self) -> Vec<Vec<Drawn>> {
        let mut letters = self.seen();
        letters.sort_by(|a, b| {
            let (a, b) = (a.place.origin, b.place.origin);
            a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x))
        });
        let mut lines: Vec<Vec<Drawn>> = Vec::new();
        for letter in letters {
            match lines.last_mut() {
                Some(line)
                    if line.last().is_some_and(|last| {
                        last.place.top() == letter.place.top()
                            && letter.place.left() - last.place.right() < last.em() * 0.6
                    }) =>
                {
                    line.push(letter);
                }
                _ => lines.push(vec![letter]),
            }
        }
        lines
    }

    /// The words that go on in the next line, and those whose end is not there. GPUI does not give the letters that are
    /// wholly outside of their part to the renderer, so the drawn words are compared with the `known` ones.
    ///
    /// `edge` is the end of what is seen of a page that goes on below it.
    fn parts_of_words(&self, known: &HashSet<String>, edge: Option<f32>) -> Vec<String> {
        // a path may be broken anywhere, and the letters of Japanese and Chinese too
        let of_a_word = |c: char| c.is_alphabetic() && c < '\u{1100}';
        let known_with =
            |part: &dyn Fn(&str) -> bool| known.iter().any(|w| !w.contains(['/', '\\']) && part(w));
        let lines = self.lines();
        let mut faults = Vec::new();
        for line in &lines {
            let words = words_of(line);
            let last = words.last().unwrap();
            let text = text_of(last);
            // `$` is in the format of a title, a value in a box, which scrolls
            if known.contains(&text) || !text.ends_with(of_a_word) || text.contains('$') {
                continue;
            }
            let (first, end) = (last[0].place, last[last.len() - 1]);
            // the first word of the line under it that starts at `left`
            let next_at = |left: f32| {
                lines.iter().find_map(|below| {
                    let place = below[0].place;
                    let down = (place.top() - first.top()) / end.em();
                    ((place.left() - left).abs() <= SLACK && (0.9..2.).contains(&down))
                        .then(|| text_of(words_of(below)[0]))
                })
            };
            let at = first.origin.map(|v| v / 2.);
            // only a word that starts a line is broken
            let broken = next_at(first.left()).filter(|next| {
                let whole = format!("{text}{next}");
                next.starts_with(of_a_word) && known_with(&|word| word.contains(&whole))
            });
            // the next line may be below what is seen of the page; the picture of the page further down has both
            let is_last_seen = edge.is_some_and(|edge| edge - end.place.bottom() < end.em() * 1.5);
            if let Some(next) = broken {
                faults.push(format!("a broken word: {text:?} and {next:?} at {at:?}"));
            } else if !is_last_seen
                && next_at(line[0].place.left()).is_none()
                && end.mask.right() - end.place.right() < end.em()
                && known_with(&|word| word.starts_with(&text))
            {
                let line = text_of(line);
                faults.push(format!("a word without its end: {line:?} at {at:?}"));
            }
        }
        faults
    }

    /// The buttons and fields that go over the right side of the frame they are in, with that frame. Only for a window
    /// where nothing lies on something else: a dialog and the pane behind it look the same.
    fn out_of_frames(&self) -> impl Iterator<Item = (&Frame, &Frame)> {
        let height = |f: &Frame| f.place.size.height / 2.;
        let is_small = move |f: &&Frame| (16.0..48.).contains(&height(f));
        self.frames.iter().filter(is_small).filter_map(|inner| {
            let outer = self.frames.iter().find(|outer| {
                let (i, o) = (&inner.place, &outer.place);
                outer.order < inner.order
                    && i.top() >= o.top()
                    && i.bottom() <= o.bottom()
                    && i.left() >= o.left()
                    && i.left() < o.right() - SLACK
                    && inner.right > o.right() + SLACK
            });
            Some((inner, outer?))
        })
    }

    /// What is wrong with the places of the texts, in a window whose part at the top was scrolled or was not.
    fn faults(&self, scrolled: bool) -> Vec<String> {
        let mut faults = Vec::new();
        let lines = self.lines();
        // whether a letter is in the box `f`, and not on something that lies on it
        let is_on = |l: &Drawn, f: &Frame| {
            let between = |g: &Frame| {
                g.opaque
                    && (f.order + 1..l.order).contains(&g.order)
                    && g.place.contains(&l.place.center())
            };
            f.order < l.order && !self.frames.iter().any(between)
        };
        for line in &lines {
            let text = text_of(line);
            let at = line[0].place.origin.map(|v| v / 2.);
            let mut fault = |what: &str| faults.push(format!("{what}: {text:?} at {at:?}"));
            let window = Bounds::new(Point::default(), self.size);
            if line.iter().any(|l| {
                let seen = overlap(&l.place, &window);
                // what was scrolled up is seen in the picture before this one
                let is_above = scrolled && l.place.top() < 0.;
                seen.width < l.place.size.width - SLACK
                    || !is_above && seen.height < l.place.size.height - SLACK
            }) {
                fault("outside of the window");
            }
            if line
                .iter()
                .any(|l| overlap(&l.place, &l.mask).width < l.place.size.width - SLACK)
            {
                fault("cut");
            }
            if line.iter().any(Drawn::is_low) {
                fault("cut in its height");
            }
            // a button and a cell shorten their text themselves
            if text.ends_with('…') {
                fault("shortened");
            }
            if line.iter().any(|l| {
                let whole = overlap(&l.place, &l.mask).height > l.place.size.height - SLACK;
                // the page scrolls
                whole
                    && self.frames.iter().any(|f| {
                        let both = overlap(&l.place, &f.place);
                        // the ruler and the borders are no boxes of the text on them
                        f.place.size.height > l.place.size.height
                            && both.width > l.place.size.width / 2.
                            && both.height > SLACK
                            && both.height < l.place.size.height - SLACK
                            && is_on(l, f)
                    })
            }) {
                fault("higher than its box");
            }
            if line.windows(2).any(|pair| {
                self.frames.iter().any(|f| {
                    f.place.contains(&pair[0].place.center())
                        && pair[1].place.right() > f.place.right() + SLACK
                        && is_on(&pair[0], f)
                })
            }) {
                fault("wider than its box");
            }
        }
        for icon in &self.icons {
            if overlap(&icon.place, &icon.mask).width < icon.place.size.width - SLACK {
                let at = icon.place.origin.map(|v| v / 2.);
                faults.push(format!("an icon is cut at {at:?}"));
            }
        }
        let letters = self.seen();
        for (i, a) in letters.iter().enumerate() {
            let other = letters[i + 1..].iter().find(|b| {
                let both = overlap(&a.place, &b.place);
                both.width > SLACK && both.height > SLACK
            });
            if let Some(b) = other {
                let line_of = |l: &Drawn| -> String {
                    let line = lines.iter().find(|line| {
                        line.iter()
                            .any(|m| m.place == l.place && m.order == l.order)
                    });
                    line.unwrap().iter().map(|l| l.letter).collect()
                };
                faults.push(format!(
                    "on each other: {:?} and {:?} at {:?}",
                    line_of(a),
                    line_of(b),
                    a.place.origin.map(|v| v / 2.)
                ));
            }
        }
        faults.sort();
        faults.dedup();
        faults
    }
}

/// A test context whose windows are drawn by [`Letters`].
fn context(letters: &Letters) -> TestAppContext {
    let text_system = Arc::new(Wide(NoopTextSystem, letters.1.clone()));
    let renderer = letters.clone();
    let headless = HeadlessAppContext::with_platform(
        text_system.clone(),
        Arc::new(gpui_kit_assets::Assets),
        move || Ok(Some(Box::new(renderer.clone()))),
    );
    let dispatcher = headless.background_executor.dispatcher();
    let dispatcher = dispatcher.as_test().unwrap().clone();
    let mut cx = TestAppContext::build_with_text_system(dispatcher, None, text_system);
    cx.app = headless.app.clone();
    cx.background_executor = headless.background_executor.clone();
    cx.foreground_executor = headless.foreground_executor.clone();
    // it would close the application
    std::mem::forget(headless);
    cx
}

fn picture_of(cx: &mut TestAppContext, letters: &Letters, window: AnyWindowHandle) -> Picture {
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.render_to_image().unwrap();
    })
    .unwrap();
    std::mem::take(&mut *letters.0.lock().unwrap())
}

/// What the test opens, and looks at.
struct Look<'a> {
    cx: &'a mut TestAppContext,
    letters: Letters,
    faults: Vec<String>,
    /// The end of what is seen of a page that goes on below it, in our pixels.
    edge: Option<f32>,
}

impl Look<'_> {
    fn at(&mut self, name: &str, window: AnyWindowHandle) {
        let texts = self.look(name, window, false);
        // GPUI does not draw what is wholly outside: a button that is not in sight has to be missed
        let cancel: String = key!("common-button-cancel").text().split(' ').collect();
        let dialog = name.split(' ').next().unwrap();
        if WITH_CANCEL.contains(&dialog) && !texts.iter().any(|text| text.contains(&cancel)) {
            self.faults
                .push(format!("{name}: the button to cancel is not in sight"));
        }
        // a part of these scrolls in a window of the usual size
        if TALL.iter().any(|tall| name.starts_with(tall)) {
            let width = px(1000.);
            self.cx
                .simulate_window_resize(window, size(width, px(1600.)));
            self.look(&format!("tall: {name}"), window, false);
            // the next window opens as this one was
            self.cx
                .simulate_window_resize(window, size(width, px(700.)));
        }
    }

    /// Gives the texts that are there in their whole height.
    fn look(&mut self, name: &str, window: AnyWindowHandle, scrolled: bool) -> Vec<String> {
        let picture = picture_of(self.cx, &self.letters, window);
        if std::env::var_os("MATSU_TEST_ROOM_TEXTS").is_some() {
            println!("== {name} {:?}", picture.size.map(|v| v / 2.));
            for line in picture.lines() {
                let text = text_of(&line);
                println!("  | {:?} {text}", line[0].place.origin.map(|v| v / 2.));
            }
        }
        let mut faults = picture.faults(scrolled);
        // a button does not break its text, and with the longer words one is wider than its column: a real language
        // has to find shorter ones
        let is_settings = name.starts_with("common settings") || name.starts_with("type settings");
        if is_settings && !*IS_LONG {
            faults.extend(picture.out_of_frames().map(|(inner, outer)| {
                let on = |l: &&Drawn| inner.place.contains(&l.place.center());
                let text: String = picture
                    .letters
                    .iter()
                    .filter(on)
                    .map(|l| l.letter)
                    .collect();
                let at = inner.place.origin.map(|v| v / 2.);
                let by = (inner.right - outer.place.right()) / 2.;
                format!("a box out of its frame by {by}: {text:?} at {at:?}")
            }));
        }
        if !scrolled {
            // Windows has these often. A column is rounded to whole pixels of the screen, and a word may break.
            for scale in [1.25, 1.5] {
                self.cx.simulate_window_scale_factor_change(window, scale);
                let picture = picture_of(self.cx, &self.letters, window);
                let edge = self.edge.map(|edge| edge * scale);
                let parts = picture.parts_of_words(&self.letters.1.lock().unwrap(), edge);
                faults.extend(parts.iter().map(|part| format!("{part} (scale {scale})")));
            }
            self.cx.simulate_window_scale_factor_change(window, 2.);
        }
        let edge = self.edge.map(|edge| edge * 2.);
        faults.extend(picture.parts_of_words(&self.letters.1.lock().unwrap(), edge));
        assert!(!picture.letters.is_empty(), "{name} shows nothing");
        self.faults
            .extend(faults.iter().map(|fault| format!("{name}: {fault}")));
        let lines = picture.lines().into_iter();
        lines
            .filter(|line| !line.iter().any(Drawn::is_low))
            .map(|line| line.iter().map(|l| l.letter).collect())
            .collect()
    }

    fn editor(&mut self) -> AnyWindowHandle {
        common::open_window(self.cx)
    }

    /// Closes a window: every open one is drawn again when another one opens.
    fn close(&mut self, window: AnyWindowHandle) {
        self.cx
            .update_window(window, |_, window, _| window.remove_window())
            .unwrap();
    }

    /// Opens something with the editor of a window of its own.
    fn in_view(
        &mut self,
        name: &str,
        open: impl FnOnce(&mut EditorView, &mut Window, &mut Context<EditorView>),
    ) {
        let handle = self.editor();
        let workspace = self
            .cx
            .update(|app| crate::file_ops::windows::workspace_of(app, handle))
            .unwrap();
        let view = workspace.read_with(self.cx, |w, _| w.editor().clone());
        self.cx
            .update_window(handle, |_, window, app| {
                view.update(app, |view, cx| open(view, window, cx));
            })
            .unwrap();
        self.at(name, handle);
        self.close(handle);
    }

    /// The window that was opened last.
    fn newest(&mut self, name: &str) {
        self.cx.run_until_parked();
        let window = *self.cx.windows().last().unwrap();
        self.at(name, window);
    }

    fn everything(&mut self) {
        self.dialogs_with_arguments();
        for function in DIALOGS {
            self.function(function, "");
        }
        for function in PANES {
            self.function(function, "");
        }
        for function in DIALOGS {
            self.function(function, " beside a pane");
        }
        self.settings();
        self.windows();
    }

    fn function(&mut self, function: &str, place: &str) {
        let window = self.editor();
        common::run(self.cx, window, function);
        self.at(&format!("{function}{place}"), window);
        if function == "F_FILETREE" {
            crate::outline::file_tree_dialog::tests::open_dialog(self.cx, window);
            self.at("file tree", window);
        }
        self.close(window);
    }

    fn dialogs_with_arguments(&mut self) {
        let text = "api_key = sk-proj-0123456789abcdefABCD0123456789\nabc\n";
        let document = Document::from_utf8(text.as_bytes().to_vec()).unwrap();
        let end = document.end_pos().unwrap();
        let preview = || {
            let limits = PreviewLimits::default();
            preview_range(&document, Pos::new(0, 0), end, &limits).unwrap()
        };
        let request = crate::ai_confirm::Request {
            name: "Claude".into(),
            command_line: "claude -p".into(),
            preview: preview(),
            lead: None,
        };
        self.in_view("ai confirm", |view, window, cx| {
            drop(view.ask_ai_confirm(request, window, cx));
        });
        let request = crate::ai_ask::Request {
            material: preview(),
            target: crate::ai_send::Target::Selection,
            destinations: vec![crate::ai_ask::Destination {
                index: 0,
                name: "Claude".into(),
                command_line: "claude -p".into(),
            }],
            history: vec!["abc".into()],
            initial: 0,
        };
        self.in_view("ai ask", |view, window, cx| {
            drop(view.ask_ai_instruction(request, window, cx));
        });
        self.in_view("input", |view, window, cx| {
            let request = crate::input_dialog::InputRequest {
                title: "title".into(),
                message: "message".into(),
                default: "abc".into(),
                max_len: 10,
            };
            drop(view.open_input_dialog(request, window, cx));
        });
        self.in_view("connections", |view, window, cx| {
            let request = crate::database::pick::PickRequest {
                choices: vec![crate::database::pick::Choice {
                    name: "main".into(),
                    kind: "postgresql".into(),
                    command: "psql".into(),
                }],
                initial: None,
                note: None,
            };
            drop(view.open_connection_dialog(request, window, cx));
        });
        for with_eol in [false, true] {
            self.in_view("save as", |_, window, cx| {
                let now = (matsu_core::encoding::Encoding::Utf8, false);
                cx.spawn_in(window, async move |view, cx| {
                    if with_eol {
                        crate::file_ops::save_as_dialog::ask_options(&view, cx, now, None).await;
                    } else {
                        crate::file_ops::save_as_dialog::ask_charset(&view, cx, now).await;
                    }
                })
                .detach();
            });
        }
        let window = self.editor();
        crate::doc_types::list_assoc_tests::open_with_association(self.cx, window);
        self.at("type list with the association", window);
        self.close(window);
        let window = self.editor();
        crate::doc_types::transfer_tests::open_import_question(self.cx, window);
        self.at("type import", window);
        self.close(window);
    }

    /// The names of all the pages are in the list at the left, each in one line and above the bar of the buttons.
    fn names_of_the_pages(
        &mut self,
        name: &str,
        window: AnyWindowHandle,
        dialog: &gpui::Entity<CommonSettingsDialog>,
    ) {
        let picture = picture_of(self.cx, &self.letters, window);
        let (body, titles) = dialog.read_with(self.cx, |dialog, _| {
            let titles = dialog.pages.iter().map(|page| page.title.text());
            (dialog.body_scroll.bounds(), titles.collect::<Vec<_>>())
        });
        // the picture has two pixels for one of ours
        let (left, end) = (f32::from(body.left()) * 2., f32::from(body.bottom()) * 2.);
        let lines = picture.lines();
        let names = lines.iter().filter(|line| line[0].place.left() < left);
        let (over, names): (Vec<_>, Vec<_>) =
            names.partition(|line| line.iter().any(|l| l.place.bottom() > end));
        for line in over {
            let line = text_of(line);
            self.faults
                .push(format!("{name}: over the bar of the buttons: {line:?}"));
        }
        let names: Vec<String> = names.into_iter().map(|line| text_of(line)).collect();
        for title in titles {
            if !names.contains(&title.split(' ').collect()) {
                self.faults
                    .push(format!("{name}: not in one line in the list: {title:?}"));
            }
        }
    }

    /// Looks at a page of the settings from its top to its end.
    fn down_the_page(
        &mut self,
        name: &str,
        window: Option<AnyWindowHandle>,
        dialog: Option<gpui::Entity<CommonSettingsDialog>>,
    ) {
        let window = window.unwrap();
        self.names_of_the_pages(name, window, dialog.as_ref().unwrap());
        let before = self.faults.len();
        let body = dialog
            .unwrap()
            .read_with(self.cx, |dialog, _| dialog.body_scroll.clone());
        let end = body.max_offset().y;
        let bottom = f32::from(body.bounds().bottom());
        self.edge = (end > px(0.)).then_some(bottom);
        let mut whole = self.look(name, window, false);
        // each view shows a part of the one before
        let step = body.bounds().size.height * 0.8;
        let mut at = px(0.);
        while at < end {
            at = (at + step).min(end);
            body.set_offset(point(px(0.), -at));
            self.edge = (at < end).then_some(bottom);
            whole.extend(self.look(&format!("{name}, scrolled by {at}"), window, true));
        }
        self.edge = None;
        // what the edge of the page cuts in one picture is whole in the next one
        let of_page = self.faults.split_off(before);
        self.faults.extend(of_page.into_iter().filter(|fault| {
            let cut = |text: &String| fault.contains(&format!("cut in its height: {text:?}"));
            !whole.iter().any(cut)
        }));
    }

    fn settings(&mut self) {
        for page in Page::ALL {
            self.cx
                .update(|app| crate::common_settings::open(app, Some(page), None));
            let window = self
                .cx
                .update(|app| crate::common_settings::dialog_window(app));
            let dialog = self
                .cx
                .update(|app| crate::common_settings::current_dialog(app));
            self.down_the_page(&format!("common settings, {page:?}"), window, dialog);
        }
        for page in 0..crate::type_settings::PAGE_TITLES.len() {
            self.cx
                .update(|app| crate::type_settings::open(app, 0, Some(page), None));
            let window = self
                .cx
                .update(|app| crate::type_settings::dialog_window(app));
            let dialog = self
                .cx
                .update(|app| crate::type_settings::current_dialog(app));
            self.down_the_page(&format!("type settings, {page}"), window, dialog);
        }
        for (n, open) in crate::type_settings::tests::dialogs::OPEN_EACH
            .iter()
            .enumerate()
        {
            open(self.cx);
            self.newest(&format!("dialog {n} of the colors"));
            let window = *self.cx.windows().last().unwrap();
            self.close(window);
        }
    }

    fn windows(&mut self) {
        let window = self.editor();
        for function in ["F_FAVORITE", "F_FONT"] {
            common::run(self.cx, window, function);
            self.newest(function);
        }
        let start = crate::win_size_dialog::tests::START;
        crate::win_size_dialog::tests::open_dialog(self.cx, start);
        self.newest("window size");
        let folder = tempfile::tempdir().unwrap();
        crate::profile_manager::tests::open_dialog(self.cx, folder.path(), None);
        self.newest("profile manager");
        crate::plugin_options::tests::open_options(self.cx);
        self.newest("plugin options");
    }
}

/// The functions that open a dialog inside of the window.
const DIALOGS: [&str; 20] = [
    "F_ABOUT",
    "F_CTRL_CODE_DIALOG",
    "F_MENU_ALLFUNC",
    "F_TAGS_MAKE",
    "F_TAGJUMP_LIST",
    "F_TYPE_LIST",
    "F_WINLIST",
    "F_DLGWINLIST",
    "F_COMPARE",
    "F_DIFF_DIALOG",
    "F_PRINT_PAGESETUP",
    "F_PRINT_PREVIEW",
    "F_SEARCH_DIALOG",
    "F_REPLACE_DIALOG",
    "F_JUMP_DIALOG",
    "F_GREP_DIALOG",
    "F_GREP_REPLACE_DLG",
    "F_EXECMD_DIALOG",
    "F_ONELINER_DIALOG",
    "F_ISEARCH_NEXT",
];

/// Those of them that have the button キャンセル.
const WITH_CANCEL: [&str; 11] = [
    "F_CTRL_CODE_DIALOG",
    "F_TAGS_MAKE",
    "F_TAGJUMP_LIST",
    "F_TYPE_LIST",
    "F_COMPARE",
    "F_DIFF_DIALOG",
    "F_PRINT_PAGESETUP",
    "F_GREP_DIALOG",
    "F_GREP_REPLACE_DLG",
    "F_EXECMD_DIALOG",
    "F_ONELINER_DIALOG",
];

/// The dialogs that are looked at in a high window too, where nothing of them scrolls.
const TALL: [&str; 3] = ["F_GREP_", "F_PRINT_PAGESETUP", "ai ask"];

/// The panes, which every window has after one opened it: a dialog has less room then.
const PANES: [&str; 3] = ["F_OUTLINE", "F_BOOKMARK_VIEW", "F_FILETREE"];

/// The cells of lists that may be shortened, by the names of the pictures. For the heads of the list of tags, the
/// columns have a part of the width each; the place of the result is in full below the table of the page.
const CELLS: [(&str, &[Key]); 2] = [
    (
        "F_TAGJUMP_LIST",
        &[
            key!("tags-list-column-depth"),
            key!("tags-list-column-line"),
            key!("tags-list-column-kind"),
        ],
    ),
    (
        "common settings, Ai",
        &[
            key!("settings-ai-output-replace"),
            key!("settings-ai-output-next-line"),
            key!("settings-ai-output-log-only"),
        ],
    ),
];

/// The boxes whose text may be cut, by the names of the pictures: a value, which scrolls, and a grey text that a label
/// before the box says too.
const IN_BOXES: [(&str, Key); 4] = [
    ("common settings, Format", key!("defaults-date-format")),
    ("common settings, Format", key!("defaults-time-format")),
    ("F_GREP_", key!("grep-folder-hint")),
    ("F_REPLACE_DIALOG", key!("search-replacement-hint")),
];

/// What does not count: a value in a box that scrolls, and a cell of a list. (Our own texts have three dots and not
/// `…`.)
fn is_fine(fault: &str) -> bool {
    let without_blanks = |text: &str| text.split(' ').collect::<String>();
    // what scrolls, and the ruler, which shows the top of its numbers
    let low = fault.split_once(": cut in its height: \"");
    let is_low = low.is_some_and(|(name, rest)| {
        let scrolls = [
            // their lists
            "common settings, Keys",
            "common settings, Plugin",
            "F_MENU_ALLFUNC",
            "F_TYPE_LIST",
            "type list with the association",
            // the part above their buttons
            "F_GREP_",
            "F_PRINT_PAGESETUP",
            "ai ask",
            // the details of what is sent, which are whole in "ai confirm"
            "tall: ai ask",
        ];
        scrolls.iter().any(|place| name.starts_with(place))
            || rest
                .split('"')
                .next()
                .is_some_and(|text| text.parse::<u32>().is_ok())
    });
    let in_box = [": a word without its end: \"", ": cut: \""]
        .iter()
        .find_map(|what| fault.split_once(what))
        .and_then(|(name, rest)| Some((name, rest.split_once("\" at ")?.0)));
    let cell = fault
        .split_once(": shortened: \"")
        .and_then(|(name, rest)| Some((name, rest.split_once('…')?.0)));
    [
        // the title of a window and of a tab, and the marks of a list
        ": \"${w?",
        "cut: \"１２３",
        // the text of the editor, whose letters have the width of its cells and not of the font
        "on each other: \"[EOF]\" and \"[EOF]\"",
        // the rows of a list, which is all that this one has
        "F_MENU_ALLFUNC beside a pane: shortened",
        // the heading over the numbers of the columns is a short form (`Col`), which no language makes longer
        "F_BOOKMARK_VIEW: a broken word: \"Ceeo\"",
        // a row of the tree
        "file tree: shortened: \"<",
    ]
    .iter()
    .any(|fine| fault.contains(fine))
        || is_low
        || in_box.is_some_and(|(name, start)| {
            let name = name.trim_start_matches("tall: ");
            IN_BOXES.iter().any(|(place, key)| {
                name.starts_with(place) && without_blanks(key.text()).starts_with(start)
            })
        })
        // the title of a window again, after a gap
        || (fault.starts_with("common settings, Window") && fault.contains("cut: \"["))
        || cell.is_some_and(|(name, start)| {
            CELLS.iter().any(|(place, keys)| {
                name.starts_with(place)
                    && keys.iter().any(|key| without_blanks(key.text()).starts_with(start))
            })
        })
}

/// Set for the processes of their own, to the tag of the language or to [`LONG`].
const ALONE: &str = "MATSU_TEST_ROOM";
/// English with longer words.
const LONG: &str = "long";

/// Held by the tests that set the language, which the whole process has.
static LANGUAGE: Mutex<()> = Mutex::new(());

fn only_one_language() -> MutexGuard<'static, ()> {
    LANGUAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// To look at what was found, and at where each text is (`MATSU_TEST_ROOM_TEXTS=1`), run it with the variable set:
/// `MATSU_TEST_ROOM=fr cargo test -p matsu-ui --lib the_dialogs_have_room -- --nocapture`.
#[test]
fn the_dialogs_have_room_for_the_texts_of_every_language_and_for_longer_ones() {
    let Ok(texts) = std::env::var(ALONE) else {
        std::thread::scope(|scope| {
            for texts in Language::COMPLETE.iter().map(|l| l.tag()).chain([LONG]) {
                scope.spawn(move || in_a_process_of_its_own(texts));
            }
        });
        return;
    };
    // the dialogs show the current folder, and the root is short on every machine
    let folder = std::env::current_dir().unwrap();
    std::env::set_current_dir(folder.ancestors().last().unwrap()).unwrap();
    let _language = only_one_language();
    // first of all: the settings take their default names, as those of the file types, when they are read
    if texts == LONG {
        matsu_i18n::set_language(Language::English);
        matsu_i18n::long_texts::turn_on();
    } else {
        let language = Language::ALL.into_iter().find(|l| l.tag() == texts);
        matsu_i18n::set_language(language.expect("the tag of a language"));
    }
    let letters = Letters::default();
    let mut cx = context(&letters);
    let ini = "[Common]\r\nbDispFUNCKEYWND=1\r\n";
    let (_ini, _) = common::setup(&mut cx, ini);
    cx.update(|app| {
        app.set_global(crate::app::MenuKeyMap(KeyMap::default()));
        let prefs = crate::print_setting::PrintPrefs::load(crate::settings::ini_store(app));
        crate::print_setting::install(app, prefs);
    });
    let mut look = Look {
        cx: &mut cx,
        letters,
        faults: Vec::new(),
        edge: None,
    };
    look.everything();
    look.faults.retain(|fault| !is_fine(fault));
    assert!(look.faults.is_empty(), "{:#?}", look.faults);
    cx.quit();
}

/// Words of many widths, each in a column as wide as [`widest_word`] says.
struct Columns(Vec<String>);

impl Render for Columns {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = px(14.);
        let column = |word: &String| {
            let width = widest_word(word, size, cx);
            div().h(px(40.)).w(width).child(word.clone())
        };
        let columns: Vec<_> = self.0.iter().map(column).collect();
        div()
            .size_full()
            .flex()
            .flex_wrap()
            .gap_4()
            .text_size(size)
            .children(columns)
    }
}

#[test]
fn a_word_has_room_in_its_column_at_every_scale() {
    let letters = Letters::default();
    let mut cx = context(&letters);
    let _ini = common::setup(&mut cx, "");
    let words = (1..12).flat_map(|i| (1..12).map(move |o| "i".repeat(i) + &"o".repeat(o) + "n"));
    let words = words.collect();
    let window: AnyWindowHandle = cx.add_window(|_, _| Columns(words)).into();
    cx.simulate_window_resize(window, size(px(1600.), px(1200.)));
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        cx.simulate_window_scale_factor_change(window, scale);
        let picture = picture_of(&mut cx, &letters, window);
        assert!(!picture.letters.is_empty());
        let faults = picture.parts_of_words(&letters.1.lock().unwrap(), None);
        assert!(faults.is_empty(), "scale {scale}: {faults:#?}");
    }
    cx.quit();
}

fn in_a_process_of_its_own(texts: &str) {
    let name =
        "room_tests::the_dialogs_have_room_for_the_texts_of_every_language_and_for_longer_ones";
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact"])
        .env(ALONE, texts)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{texts}: {out}");
    assert!(out.contains("1 passed"), "{texts}: {out}");
}

/// The drop-down list `id` as it was drawn: its text, after a look at its arrow, which is whole, at the right end of
/// the button and not on the text.
fn list_with_arrow(
    cx: &mut TestAppContext,
    letters: &Letters,
    window: AnyWindowHandle,
    id: &'static str,
) -> String {
    let picture = picture_of(cx, letters, window);
    let button = common::visual(cx, window)
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("{id} is not drawn"))
        .map(|v| f32::from(v) * 2.);
    let icons = picture.icons.iter();
    let arrows: Vec<_> = icons
        .filter(|icon| button.contains(&icon.place.center()))
        .collect();
    let [arrow] = arrows[..] else {
        panic!("{id} has not one arrow: {arrows:?}");
    };
    let seen = overlap(&arrow.place, &arrow.mask);
    assert!(
        seen.width >= arrow.place.size.width - SLACK
            && seen.height >= arrow.place.size.height - SLACK,
        "the arrow of {id} is cut: {arrow:?}"
    );
    // the padding of the button (`px_2p5`) and its border
    let gap = button.right() - arrow.place.right();
    assert!((0. ..=24.).contains(&gap), "{id}: {arrow:?} in {button:?}");
    let mut text = picture.seen();
    text.retain(|l| button.contains(&l.place.center()));
    text.sort_by(|a, b| a.place.left().total_cmp(&b.place.left()));
    for l in &text {
        assert!(
            l.place.right() <= arrow.place.left(),
            "{id}: {l:?} is on the arrow {arrow:?}"
        );
    }
    text.iter().map(|l| l.letter).collect()
}

/// The arrow is an icon and no letter of the label: a button without a name of its own is named by its label for a
/// screen reader. A name that has no room ends with `…` before the arrow.
#[test]
fn the_lists_of_the_settings_have_an_arrow_that_is_not_in_their_text() {
    use matsu_config::settings::keywords::{SetDraft, store_sets};
    let _language = only_one_language();
    // the names below are Japanese, and with `ALONE` the process may have another language
    matsu_i18n::set_language(Language::Japanese);
    let letters = Letters::default();
    let mut cx = context(&letters);
    let long = "長い名前".repeat(8);
    let mut profile = matsu_config::Profile::new();
    let set = SetDraft {
        name: long.clone(),
        case_sensitive: true,
        words: vec!["if".into()],
    };
    store_sets(&mut profile, &[set]).unwrap();
    profile.set("CustMenu", "szCMN[00]", &long).unwrap();
    // the number after 4 is the first keyword set of the type
    let ints = "0,10240,0,4,0,-1,0,0,0,0,0,0";
    profile.set("Types(0)", "nInts", ints).unwrap();
    let ini = String::from_utf8(profile.to_bytes()).unwrap();
    let (_ini, _) = common::setup(&mut cx, ini.trim_start_matches('\u{feff}'));
    let mut text_of = |page: Page, id| {
        cx.update(|app| crate::common_settings::open(app, Some(page), None));
        let window = cx.update(|app| crate::common_settings::dialog_window(app));
        list_with_arrow(&mut cx, &letters, window.unwrap(), id)
    };
    let kind = "ファイル操作系";
    assert_eq!(text_of(Page::Toolbar, "toolbar-kind"), kind);
    assert_eq!(text_of(Page::Keys, "keybind-kind"), kind);
    assert_eq!(text_of(Page::CustomMenu, "custmenu-kind"), kind);
    assert_eq!(text_of(Page::MainMenu, "mainmenu-kind"), kind);
    assert_eq!(text_of(Page::Window, "window-language"), "日本語");
    let is_long = |id: &str, text: String| {
        let is_start = |start: &str| start.len() > 12 && long.starts_with(start);
        let is_right = text == long || text.strip_suffix('…').is_some_and(is_start);
        assert!(is_right, "{id}: {text:?}");
    };
    is_long("menu", text_of(Page::CustomMenu, "custmenu-menu"));
    is_long("set", text_of(Page::Keyword, "keyword-set"));

    // the color page of the basic type
    cx.update(|app| crate::type_settings::open(app, 0, Some(1), None));
    let window = cx.update(|app| crate::type_settings::dialog_window(app));
    let text = list_with_arrow(&mut cx, &letters, window.unwrap(), "keyword-set-1");
    is_long("set of the type", text);
    cx.quit();
}
