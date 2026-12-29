//! The choice of the language on the page 「ウィンドウ」 (ADR-0036, stage 3).
//!
//! The test of the change opens every window and dialog it can, changes the language with OK of the page and looks at
//! every text that is drawn after it. GPUI's test platform builds no accessibility tree, so the texts are taken where
//! all of them pass: the text system, which gets each line to lay out ([`Recorder`]).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use gpui::{
    Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, LineLayout, NoopTextSystem,
    Pixels, PlatformTextSystem, RenderGlyphParams, Size, TestAppContext, TestDispatcher,
    TextRenderingMode,
};
use matsu_commands::keymap::KeyMap;
use matsu_config::settings::TextDefault;
use matsu_core::buffer::Document;
use matsu_core::model::DocumentModel;
use matsu_i18n::Language::{English, Japanese, SimplifiedChinese};

use super::tests::{
    Ini, cancel, choose, ok, open_window, run, setup, type_in, visual, with_dialog,
};
use crate::ai_confirm::tests::in_a_process_of_its_own;

use crate::document::SharedDocument;
use crate::file_ops::windows::open_editor_window;

/// Set for the process of its own: the language is one for the whole process.
const ALONE: &str = "MATSU_TEST_LANGUAGE_CHANGE";

/// The text system of the tests, which remembers the lines that it lays out.
struct Recorder {
    system: NoopTextSystem,
    texts: Mutex<BTreeSet<String>>,
}

impl PlatformTextSystem for Recorder {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.system.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.system.all_font_names()
    }
    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        self.system.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.system.font_metrics(font_id)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Bounds<f32>> {
        self.system.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Size<f32>> {
        self.system.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: FontId, ch: char) -> Option<GlyphId> {
        self.system.glyph_for_char(font, ch)
    }
    fn glyph_raster_bounds(
        &self,
        params: &RenderGlyphParams,
    ) -> gpui::Result<Bounds<DevicePixels>> {
        self.system.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        self.system.rasterize_glyph(params, bounds)
    }
    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.texts.lock().unwrap().insert(text.to_owned());
        self.system.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.system.recommended_rendering_mode(font, size)
    }
}

/// Everything that the application shows now: the lines of all windows, their titles and the menus.
fn shown(cx: &mut TestAppContext, recorder: &Recorder) -> BTreeSet<String> {
    // A line that the last frame had is not laid out again, unless there are new fonts.
    cx.update(|app| app.text_system().add_fonts(Vec::new()))
        .unwrap();
    recorder.texts.lock().unwrap().clear();
    cx.update(|app| app.refresh_windows());
    cx.run_until_parked();
    let mut texts = std::mem::take(&mut *recorder.texts.lock().unwrap());
    for handle in cx.windows() {
        texts.extend(
            visual(cx, handle)
                .window_title()
                .map(|t| format!("title: {t}")),
        );
    }
    fn items(menu: &gpui::OwnedMenu, texts: &mut BTreeSet<String>) {
        texts.insert(menu.name.to_string());
        for item in &menu.items {
            match item {
                gpui::OwnedMenuItem::Action { name, .. } => {
                    texts.insert(name.clone());
                }
                gpui::OwnedMenuItem::Submenu(menu) => items(menu, texts),
                _ => {}
            }
        }
    }
    let menus = cx.update(|app| {
        let mut menus = app.get_menus().unwrap_or_default();
        menus.extend(
            crate::app::KindMenus::of(app, crate::tabs::content::MenuKind::Editor)
                .unwrap_or_default(),
        );
        menus
    });
    for menu in &menus {
        items(menu, &mut texts);
    }
    texts
}

fn japanese(texts: &BTreeSet<String>) -> Vec<&str> {
    let is_japanese = |c: char| matches!(c, '\u{3000}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}');
    texts
        .iter()
        .map(String::as_str)
        .filter(|text| text.contains(is_japanese))
        .collect()
}

fn choose_language(
    cx: &mut TestAppContext,
    handle: gpui::AnyWindowHandle,
    language: matsu_i18n::Language,
) {
    run(cx, handle, "F_OPTION_WINDOW");
    let index = matsu_i18n::Language::COMPLETE
        .iter()
        .position(|l| *l == language)
        .unwrap();
    choose(cx, "language", index as i32);
    ok(cx);
    assert_eq!(matsu_i18n::language(), language);
}

/// The functions that open a dialog or a pane inside of the window. Each gets a window of its own.
const IN_THE_WINDOW: [&str; 23] = [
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
    "F_OUTLINE",
    "F_BOOKMARK_VIEW",
    "F_FILETREE",
    "F_ISEARCH_NEXT",
];

#[test]
fn everything_that_is_open_takes_the_language_that_ok_chooses() {
    if std::env::var_os(ALONE).is_none() {
        in_a_process_of_its_own(
            "common_settings::tests_language::everything_that_is_open_takes_the_language_that_ok_chooses",
            ALONE,
        );
        return;
    }
    let recorder = Arc::new(Recorder {
        system: NoopTextSystem,
        texts: Mutex::default(),
    });
    let mut cx =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, recorder.clone());
    let cx = &mut cx;
    // a file with defaults of the old language, as OK of an earlier version wrote them
    let ini = format!(
        "[Common]\r\nbDispFUNCKEYWND=1\r\nszWinCaptionActive={}\r\n[Types(0)]\r\nszTypeName=基本\r\n[Types(1)]\r\nszTypeName=私のタイプ\r\n[Print]\r\nPS[00].szSName=印刷設定 1\r\n",
        TextDefault::ActiveTitle.text()
    );
    let (ini, handle) = setup(cx, &ini);
    let start = ini.profile();
    cx.update(|app| {
        app.set_global(crate::app::MenuKeyMap(KeyMap::default()));
        let prefs = crate::print_setting::PrintPrefs::load(crate::settings::ini_store(app));
        crate::print_setting::install(app, prefs);
        crate::app::refresh_menus(app);
    });
    let mut in_japanese = shown(cx, &recorder);
    // each of them really opens: it adds texts to the ones of the others
    let mut opened = |cx: &mut TestAppContext, what: &str| {
        let texts = shown(cx, &recorder);
        // the name of the new window does not count
        let its_own = texts
            .difference(&in_japanese)
            .any(|text| !text.contains("(無題)"));
        assert!(its_own, "{what} shows nothing of its own");
        in_japanese = texts;
    };
    for function in IN_THE_WINDOW {
        let window = open_window(cx);
        run(cx, window, function);
        opened(cx, function);
    }
    // a document with functions, whose outline has words of the language beside the names
    let source = cx
        .update(|cx| {
            let text = "class A {\n\tint f();\n};\nint A::f()\n{\n}\nint g()\n{\n}\n";
            let document = Document::from_utf8(text.as_bytes().to_vec()).unwrap();
            let model = DocumentModel::new(document);
            open_editor_window(cx, SharedDocument::new(model, Some("/a.cpp".into())), None)
        })
        .unwrap();
    run(cx, source, "F_OUTLINE");
    opened(cx, "the outline of a source");
    // the windows of their own
    for function in ["F_FAVORITE", "F_OPTION_TYPE", "F_FONT"] {
        run(cx, handle, function);
        opened(cx, function);
    }
    let profiles = tempfile::tempdir().unwrap();
    crate::profile_manager::tests::open_dialog(cx, profiles.path(), None);
    opened(cx, "the profile manager");

    assert!(in_japanese.contains("C++ メソッドツリー"), "the outline");
    choose_language(cx, handle, English);
    let in_english = shown(cx, &recorder);
    assert!(
        in_english.iter().any(|text| text.contains("Global")),
        "the outline"
    );
    assert_eq!(
        japanese(&in_english),
        [
            // the sample and a name of a font, the characters of the 句読点 of a type, and the name that the user
            // gave a type
            "AaBbYyZz 0123 あいうえお アイウエオ 漢字",
            "、。，．､｡,.",
            "私のタイプ ( txt,log,1st,err,ps )",
            "ＭＳ ゴシック",
        ],
    );
    let profile = ini.profile();
    assert_eq!(profile.get("MATSU", "Language"), Some("en"));
    assert_eq!(
        profile.get("Common", "szWinCaptionActive"),
        Some(TextDefault::ActiveTitle.text_for(English).as_str())
    );
    assert_eq!(profile.get("Types(0)", "szTypeName"), Some("Default"));
    assert_eq!(profile.get("Types(1)", "szTypeName"), Some("私のタイプ"));
    assert_eq!(
        profile.get("Print", "PS[00].szSName"),
        Some("Print settings 1")
    );

    look_at_chinese(cx, handle, &recorder, &ini);
    let again = shown(cx, &recorder);
    let differ: Vec<_> = again.symmetric_difference(&in_english).collect();
    assert!(differ.is_empty(), "{differ:?}");

    choose_language(cx, handle, Japanese);
    // GPUI's test window does not know the title that a window was opened with, only one that was set later
    in_japanese.extend(
        [
            "タイプ別設定",
            "フォント",
            "プロファイルマネージャ",
            "履歴とお気に入りの管理",
        ]
        .map(|title| format!("title: {title}")),
    );
    let back = shown(cx, &recorder);
    let differ: Vec<_> = back.symmetric_difference(&in_japanese).collect();
    assert!(differ.is_empty(), "{differ:?}");
    let profile = ini.profile();
    assert_eq!(profile.get("MATSU", "Language"), Some("ja"));
    for (section, key) in [
        ("Common", "szWinCaptionActive"),
        ("Types(0)", "szTypeName"),
        ("Print", "PS[00].szSName"),
    ] {
        assert_eq!(profile.get(section, key), start.get(section, key), "{key}");
    }
    cx.quit();
}

/// From English to Simplified Chinese and back: everything that is open takes it.
fn look_at_chinese(
    cx: &mut TestAppContext,
    handle: gpui::AnyWindowHandle,
    recorder: &Recorder,
    ini: &Ini,
) {
    let font = |cx: &mut TestAppContext| {
        cx.update(|app| gpui_component::Theme::global(app).font_family.clone())
    };
    let own_font = font(cx);
    choose_language(cx, handle, SimplifiedChinese);
    assert_eq!(&*gpui_component::locale(), "zh-CN");
    // every font counts as installed in the tests
    assert_ne!(font(cx), own_font);
    let texts = shown(cx, recorder);
    let is_kana = |c: char| matches!(c, '\u{3041}'..='\u{30fa}');
    let kana: Vec<_> = texts.iter().filter(|text| text.contains(is_kana)).collect();
    assert_eq!(
        kana,
        [
            "AaBbYyZz 0123 あいうえお アイウエオ 漢字",
            "私のタイプ ( txt,log,1st,err,ps )",
            "ＭＳ ゴシック",
        ],
    );
    for text in ["title: 配置文件管理器", "插入", "C++ 方法树"] {
        assert!(texts.contains(text), "{text}");
    }

    let profile = ini.profile();
    assert_eq!(profile.get("MATSU", "Language"), Some("zh-Hans"));
    assert_eq!(profile.get("Types(1)", "szTypeName"), Some("私のタイプ"));

    choose_language(cx, handle, English);
    assert_eq!(font(cx), own_font);
    assert_eq!(&*gpui_component::locale(), "en");
}

/// The names are in their own languages, so the test finds them by their place in the list.
#[gpui::test]
fn the_list_of_the_languages_takes_the_one_that_is_chosen(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_OPTION_WINDOW");
    let dialog = cx.update(|app| super::dialog_window(app)).unwrap();
    let chosen = |cx: &mut TestAppContext| {
        with_dialog(cx, |d, _, _| {
            super::pages::window::chosen_language(d.values())
        })
    };
    assert_eq!(chosen(cx), Japanese);
    for (at, language) in matsu_i18n::Language::COMPLETE.iter().enumerate() {
        let cx = visual(cx, dialog);
        let button = cx.debug_bounds("window-language").expect("the list");
        cx.simulate_click(button.center(), gpui::Modifiers::none());
        for _ in 0..=at {
            cx.simulate_keystrokes("down");
        }
        cx.simulate_keystrokes("enter");
        assert_eq!(chosen(cx), *language);
    }
    // nothing changes before OK
    assert_eq!(matsu_i18n::language(), Japanese);
    cancel(cx);
}

/// OK that changes something else, and キャンセル after a choice of a language.
#[gpui::test]
fn a_file_without_a_language_stays_without_one(cx: &mut TestAppContext) {
    let (ini, handle): (Ini, _) = setup(cx, "[Common]\r\nbMenuIcon=1\r\n");
    run(cx, handle, "F_OPTION_WINDOW");
    with_dialog(cx, |d, _, _| assert_eq!(d.values().int("language"), 0));
    type_in(cx, "win_caption_active", "$f");
    ok(cx);
    assert_eq!(ini.get("szWinCaptionActive").as_deref(), Some("$f"));
    assert_eq!(ini.profile().get("MATSU", "Language"), None);
    run(cx, handle, "F_OPTION_WINDOW");
    choose(cx, "language", 1);
    let before = ini.bytes();
    cancel(cx);
    assert_eq!(ini.bytes(), before);
    assert_eq!(matsu_i18n::language(), Japanese);
}
