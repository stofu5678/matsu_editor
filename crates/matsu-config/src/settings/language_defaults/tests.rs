//! Tests of the defaults of each language and of their conversion.

use matsu_i18n::Language::{
    English, French, Japanese, Korean, Portuguese, SimplifiedChinese, Spanish,
};

use super::super::doc_types::is_unused_slot;
use super::*;

/// Every default that a file can have, as MATSU Editor writes it in Japanese, and some values of the user.
const JAPANESE: &str = "\
;サクラエディタ 共通設定\r\n\
\r\n\
[Common]\r\n\
szWinCaptionActive=${w?$h$:アウトプット$:${I?$f$n$:$N$n$}$}${U?(更新)$} - $A $V ${R?(ビューモード)$:(上書き禁止)$}${M?  【キーマクロの記録中】$} $<profile>\r\n\
szWinCaptionInactive=${w?$h$:アウトプット$:$f$n$}${U?(更新)$} - $A $V ${R?(ビューモード)$:(上書き禁止)$}${M?  【キーマクロの記録中】$} $<profile>\r\n\
szTabWndCaption=${w?【Grep】$h$:【アウトプット】$:$f$n$}${U?(更新)$}${R?(ビューモード)$:(上書き禁止)$}${M?【キーマクロの記録中】$}\r\n\
nDateFormatType=1\r\n\
szDateFormat=yyyy'年'M'月'd'日('dddd')'\r\n\
szTimeFormat=tthh'時'mm'分'ss'秒'\r\n\
\r\n\
[Nickname]\r\n\
ArrNum=7\r\n\
From00=%DeskTop%\\\r\nTo00=デスクトップ\\\r\n\
From01=%Personal%\\\r\nTo01=マイドキュメント\\\r\n\
From02=%Cache%\\Content.IE5\\\r\nTo02=IEキャッシュ\\\r\n\
From03=%TEMP%\\\r\nTo03=TEMP\\\r\n\
From04=%Common DeskTop%\\\r\nTo04=共有デスクトップ\\\r\n\
From05=%Common Documents%\\\r\nTo05=共有ドキュメント\\\r\n\
From06=%AppData%\\\r\nTo06=アプリデータ\\\r\n\
\r\n\
[Print]\r\n\
PS[00].szSName=印刷設定 1\r\n\
PS[07].szSName=印刷設定 8\r\n\
\r\n\
[Types(0)]\r\nszTypeName=基本\r\n\
[Types(1)]\r\nszTypeName=テキスト\r\n\
[Types(7)]\r\nszTypeName=アセンブラ\r\n\
[Types(9)]\r\nszTypeName=MS-DOSバッチファイル\r\n\
[Types(15)]\r\nszTypeName=リッチテキスト\r\n\
[Types(16)]\r\nszTypeName=設定ファイル\r\n\
[Types(19)]\r\nszTypeName=シェルスクリプト\r\n\
\r\n\
[MainMenu]\r\n\
nMainMenuNum=5\r\n\
MM[000]=1,0,0,O,ワンライナー\r\n\
MM[001]=1,0,0,G,生成 AI\r\n\
MM[002]=2,0,0,,そのまま送る\r\n\
MM[003]=0,0,0,,,編集してください\r\n\
MM[004]=1,1,30101,N,\r\n";

fn profile(text: &str) -> Profile {
    let mut bytes = vec![0xef, 0xbb, 0xbf];
    bytes.extend_from_slice(text.as_bytes());
    Profile::from_bytes(&bytes)
}

fn is_japanese(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}')
}

/// The values of the file that are not ASCII.
fn japanese_values(profile: &Profile) -> Vec<&str> {
    profile
        .section_names()
        .flat_map(|section| profile.entries(section))
        .map(|(_, value)| value)
        .filter(|value| value.contains(is_japanese))
        .collect()
}

#[test]
fn every_default_goes_to_english_and_back_to_the_same_bytes() {
    let original = profile(JAPANESE);
    let mut p = original.clone();
    assert!(convert_defaults(&mut p, Japanese, English).unwrap());
    assert_eq!(japanese_values(&p), Vec::<&str>::new());
    for (section, key, value) in [
        ("Common", "szDateFormat", "M'/'d'/'yyyy dddd"),
        ("Common", "szTimeFormat", "hh':'mm':'ss' 'tt"),
        ("Nickname", "To02", "IE Cache\\"),
        ("Print", "PS[07].szSName", "Print settings 8"),
        ("Types(0)", "szTypeName", "Default"),
        ("Types(19)", "szTypeName", "Shell script"),
        ("MainMenu", "MM[000]", "1,0,0,O,One-liner"),
        ("MainMenu", "MM[002]", "2,0,0,,Send as it is"),
        // the access key is a comma
        ("MainMenu", "MM[003]", "0,0,0,,,Please edit"),
    ] {
        assert_eq!(p.get(section, key), Some(value), "[{section}] {key}");
    }
    assert!(convert_defaults(&mut p, English, Japanese).unwrap());
    assert_eq!(p.to_bytes(), original.to_bytes());
}

#[test]
fn every_default_goes_from_each_language_to_each_other_and_back() {
    let japanese = profile(JAPANESE);
    let in_language = |language| {
        let mut p = japanese.clone();
        convert_defaults(&mut p, Japanese, language).unwrap();
        p
    };
    for from in Language::ALL {
        let original = in_language(from);
        for to in Language::ALL {
            let mut p = original.clone();
            convert_defaults(&mut p, from, to).unwrap();
            // over another language it comes to the same as from Japanese at once
            assert_eq!(p.to_bytes(), in_language(to).to_bytes(), "{from:?} {to:?}");
            convert_defaults(&mut p, to, from).unwrap();
            assert_eq!(p.to_bytes(), original.to_bytes(), "{from:?} {to:?}");
        }
    }
}

/// Two defaults of one kind with the same text in a language could not be told apart, and one would come back as the
/// other.
#[test]
fn the_defaults_of_one_kind_differ_in_every_language() {
    let folders = FILE_NAME_ROWS.map(|(_, text)| text);
    for keys in [&TYPE_NAMES[..], &MENU_NAMES[..], &folders[..]] {
        for language in Language::ALL {
            let texts: std::collections::BTreeSet<_> =
                keys.iter().map(|key| key.text_for(language)).collect();
            assert_eq!(texts.len(), keys.len(), "{language:?} {texts:?}");
        }
    }
}

#[test]
fn the_chinese_defaults_are_the_ones_of_sakura() {
    // CShareData::InitShareData with the texts of sakura_rc_zh-CN.rc
    let mut p = profile(JAPANESE);
    assert!(convert_defaults(&mut p, Japanese, SimplifiedChinese).unwrap());
    for (section, key, value) in [
        (
            "Common",
            "szTabWndCaption",
            "${w?[Grep]$h$:[输出]$:$f$n$}${U?(更新中)$}${R?(查看模式)$:(只读)$}${M?[录制 按键宏]$}",
        ),
        ("Common", "szDateFormat", "yyyy'年'M'月'd'日' dddd"),
        ("Common", "szTimeFormat", "HH':'mm':'ss"),
        ("Nickname", "To00", "桌面\\"),
        ("Print", "PS[07].szSName", "打印设置 8"),
        ("Types(0)", "szTypeName", "默认"),
        ("Types(1)", "szTypeName", "文本"),
    ] {
        assert_eq!(p.get(section, key), Some(value), "[{section}] {key}");
    }
}

#[test]
fn the_french_defaults_are_the_ones_of_matsu_editor() {
    let mut p = profile(JAPANESE);
    assert!(convert_defaults(&mut p, Japanese, French).unwrap());
    for (section, key, value) in [
        (
            "Common",
            "szTabWndCaption",
            "${w?[Grep]$h$:[Sortie]$:$f$n$}${U?(modifié)$}${R?(mode consultation)$:(lecture seule)$}${M?[ENR macro clavier]$}",
        ),
        ("Common", "szDateFormat", "dddd d MMMM yyyy"),
        ("Common", "szTimeFormat", "HH':'mm':'ss"),
        ("Nickname", "To00", "Bureau\\"),
        ("Print", "PS[07].szSName", "Paramètres d'impression 8"),
        ("Types(0)", "szTypeName", "Par défaut"),
    ] {
        assert_eq!(p.get(section, key), Some(value), "[{section}] {key}");
    }
}

#[test]
fn the_spanish_defaults_are_the_ones_of_matsu_editor() {
    let mut p = profile(JAPANESE);
    assert!(convert_defaults(&mut p, Japanese, Spanish).unwrap());
    for (section, key, value) in [
        (
            "Common",
            "szTabWndCaption",
            "${w?[Grep]$h$:[Salida]$:$f$n$}${U?(modificado)$}${R?(modo de consulta)$:(solo lectura)$}${M?[GRAB. macro de teclado]$}",
        ),
        ("Common", "szDateFormat", "dddd, d 'de' MMMM 'de' yyyy"),
        ("Common", "szTimeFormat", "HH':'mm':'ss"),
        ("Nickname", "To00", "Escritorio\\"),
        ("Print", "PS[07].szSName", "Configuración de impresión 8"),
        ("Types(0)", "szTypeName", "Predeterminado"),
    ] {
        assert_eq!(p.get(section, key), Some(value), "[{section}] {key}");
    }
}

#[test]
fn the_korean_defaults_are_the_ones_of_matsu_editor() {
    let mut p = profile(JAPANESE);
    assert!(convert_defaults(&mut p, Japanese, Korean).unwrap());
    for (section, key, value) in [
        (
            "Common",
            "szTabWndCaption",
            "${w?[Grep]$h$:[출력]$:$f$n$}${U?(수정됨)$}${R?(보기 모드)$:(읽기 전용)$}${M?[키 매크로 기록 중]$}",
        ),
        ("Common", "szDateFormat", "yyyy'년 'M'월 'd'일 'dddd"),
        ("Common", "szTimeFormat", "tt h':'mm':'ss"),
        ("Nickname", "To00", "바탕 화면\\"),
        ("Print", "PS[07].szSName", "인쇄 설정 8"),
        ("Types(0)", "szTypeName", "기본"),
    ] {
        assert_eq!(p.get(section, key), Some(value), "[{section}] {key}");
    }
}

#[test]
fn the_portuguese_defaults_are_the_ones_of_matsu_editor() {
    let mut p = profile(JAPANESE);
    assert!(convert_defaults(&mut p, Japanese, Portuguese).unwrap());
    for (section, key, value) in [
        (
            "Common",
            "szTabWndCaption",
            "${w?[Grep]$h$:[Saída]$:$f$n$}${U?(modificado)$}${R?(modo de visualização)$:(somente leitura)$}${M?[GRAV macro de teclado]$}",
        ),
        ("Common", "szDateFormat", "dddd', 'd' de 'MMMM' de 'yyyy"),
        ("Common", "szTimeFormat", "HH':'mm':'ss"),
        ("Nickname", "To00", "Área de trabalho\\"),
        ("Print", "PS[07].szSName", "Configurações de impressão 8"),
        ("Types(0)", "szTypeName", "Padrão"),
    ] {
        assert_eq!(p.get(section, key), Some(value), "[{section}] {key}");
    }
}

#[test]
fn the_titles_are_the_ones_of_sakura() {
    // CShareData::InitShareData with the texts of sakura_rc_en-US.rc
    assert_eq!(
        TextDefault::ActiveTitle.text_for(English),
        "${w?$h$:Output$:${I?$f$n$:$N$n$}$}${U?(Update)$} - $A $V ${R?(View mode)$:(Read only)$}${M?  [REC Key macro]$} $<profile>"
    );
    assert_eq!(
        TextDefault::InactiveTitle.text_for(English),
        "${w?$h$:Output$:$f$n$}${U?(Update)$} - $A $V ${R?(View mode)$:(Read only)$}${M?  [REC Key macro]$} $<profile>"
    );
    assert_eq!(
        TextDefault::TabTitle.text_for(English),
        "${w?[Grep]$h$:[Output]$:$f$n$}${U?(Update)$}${R?(View mode)$:(Read only)$}${M?[REC Key macro]$}"
    );
    // the Japanese ones are in the file above: they are converted, so they are the defaults
}

#[test]
fn a_value_of_the_user_and_a_missing_key_stay() {
    // so do the backup and the dictionary, whose texts Sakura does not convert either
    let text = "\
[Common]\r\n\
szTabWndCaption=${w?【Grep】$h$:【アウトプット】$:$f$n$}!\r\n\
szDateFormat=yyyy'年'\r\n\
bBackUpPathAdvanced=0\r\n\
szBackUpPathAdvanced=(ゴミ箱)\\$0.bak\r\n\
szSomething=基本\r\n\
[Nickname]\r\nTo00=デスクトップ\r\nFrom01=デスクトップ\\\r\n\
[Print]\r\nPS[00].szSName=印刷設定 2\r\nPS[1].x=印刷設定 2\r\nPS[18446744073709551615].szSName=x\r\n\
[Types(0)]\r\nszTypeName=基本2\r\nszTypeExts=基本\r\nKDct[00]=0,【辞書ファイルが見つかりません】,a.txt\r\n\
[Types(20)]\r\nszTypeName=設定20\r\n[Types(21)]\r\nszTypeName=設定22\r\n\
[MainMenu]\r\nMM[000]=0,0,0,X,私のメニュー\r\nMM[001]=1,1,0,X,生成 AI\r\nMM[002]=1,0,30101,X,生成 AI\r\nMM[003]=1\r\n\
[Other]\r\nszTypeName=基本\r\n";
    let mut p = profile(text);
    let before = p.to_bytes();
    assert!(!convert_defaults(&mut p, Japanese, English).unwrap());
    assert_eq!(p.to_bytes(), before);
    let mut empty = Profile::new();
    let before = empty.to_bytes();
    assert!(!convert_defaults(&mut empty, Japanese, English).unwrap());
    assert_eq!(empty.to_bytes(), before);
}

#[test]
fn a_row_of_the_folders_is_a_default_only_as_a_pair() {
    let mut p = profile(
        "[Nickname]\r\nArrNum=6\r\n\
         From00=%Personal%\\\r\nTo00=マイドキュメント\\\r\n\
         From01=C:\\Work\\\r\nTo01=デスクトップ\\\r\n\
         From02=%DeskTop%\\\r\nTo02=机\\\r\n\
         To03=デスクトップ\\\r\n\
         From04=%TEMP%\\\r\nTo04=デスクトップ\\\r\n\
         From05=%DeskTop%\\\r\nTo5=デスクトップ\\\r\nTo+5=デスクトップ\\\r\n",
    );
    assert!(convert_defaults(&mut p, Japanese, English).unwrap());
    let to = |key: &str| p.get("Nickname", key).unwrap();
    // the default row, wherever it is in the list
    assert_eq!(to("To00"), "My Documents\\");
    // a folder of the user with a default text, a default folder with a text of the user, no folder, and the folder and
    // the text of two default rows
    assert_eq!(to("To01"), "デスクトップ\\");
    assert_eq!(to("To02"), "机\\");
    assert_eq!(to("To03"), "デスクトップ\\");
    assert_eq!(to("To04"), "デスクトップ\\");
    // not the keys of a row
    assert_eq!(to("To5"), "デスクトップ\\");
    assert_eq!(to("To+5"), "デスクトップ\\");
}

#[test]
fn the_key_of_a_folder_has_two_digits() {
    assert_eq!(file_name_key(FILE_NAME_FROM, 3), "From03");
    assert_eq!(file_name_key(FILE_NAME_TO, 12), "To12");
}

#[test]
fn the_folders_without_their_number_are_as_many_as_the_defaults() {
    let mut p = profile(
        "[Nickname]\r\nFrom06=%TEMP%\\\r\nTo06=TEMP\\\r\nFrom05=%DeskTop%\\\r\nTo05=デスクトップ\\\r\n\
         From07=%DeskTop%\\\r\nTo07=デスクトップ\\\r\n",
    );
    assert!(convert_defaults(&mut p, Japanese, English).unwrap());
    assert_eq!(p.get("Nickname", "To05"), Some("Desktop\\"));
    assert_eq!(p.get("Nickname", "To07"), Some("デスクトップ\\"));
}

#[test]
fn only_what_a_reader_reads_and_the_program_writes_is_converted() {
    for text in [
        // other spellings of the keys
        "[Print]\r\nPS[0].szSName=印刷設定 1\r\nPS[000].szSName=印刷設定 1\r\nPS[+0].szSName=印刷設定 1\r\n",
        "[Types(00)]\r\nszTypeName=基本\r\n[Types(-1)]\r\nszTypeName=基本\r\n",
        "[MainMenu]\r\nnMainMenuNum=5\r\nMM[1]=1,0,0,G,生成 AI\r\nMM[0002]=1,0,0,G,生成 AI\r\n",
        // more than are read
        "[Print]\r\nPS[08].szSName=印刷設定 9\r\n",
        "[Other]\r\nnTypesCount=2\r\n[Types(2)]\r\nszTypeName=基本\r\n",
        "[MainMenu]\r\nnMainMenuNum=1\r\nMM[001]=1,0,0,G,生成 AI\r\n",
        "[MainMenu]\r\nMM[000]=1,0,0,G,生成 AI\r\n",
        "[Nickname]\r\nArrNum=0\r\nFrom00=%DeskTop%\\\r\nTo00=デスクトップ\\\r\n",
        // a value that the program does not write
        "[MainMenu]\r\nnMainMenuNum=1\r\nMM[000]= 1,0,0,G,生成 AI\r\n",
    ] {
        let mut p = profile(text);
        let before = p.to_bytes();
        assert!(
            !convert_defaults(&mut p, Japanese, English).unwrap(),
            "{text}"
        );
        assert_eq!(p.to_bytes(), before, "{text}");
    }
}

#[test]
fn the_same_language_changes_nothing() {
    let mut p = profile(JAPANESE);
    assert!(!convert_defaults(&mut p, Japanese, Japanese).unwrap());
}

#[test]
fn a_file_of_sakura_has_no_japanese_type_names_in_english() {
    let mut p = Profile::from_bytes(include_bytes!("../../../tests/data/sakura_sample.ini"));
    let original = p.to_bytes();
    assert!(convert_defaults(&mut p, Japanese, English).unwrap());
    let names: Vec<&str> = p
        .section_names()
        .filter_map(|section| p.get(section, "szTypeName"))
        .collect();
    assert!(names.contains(&"Default"), "{names:?}");
    assert!(names.iter().all(|name| name.is_ascii()), "{names:?}");
    assert!(convert_defaults(&mut p, English, Japanese).unwrap());
    assert_eq!(p.to_bytes(), original);
}

#[test]
fn a_type_is_known_by_its_name_in_any_language() {
    assert!(is_same_type_name("基本", "Default"));
    assert!(is_same_type_name("Mine", "Mine"));
    assert!(!is_same_type_name("Set 20", "設定20"));
    assert!(!is_same_type_name("テキスト", "Default"));
    let placeholder = |name: &str| {
        let p = profile(&format!(
            "[Types(20)]\r\nszTypeName={name}\r\nszTypeExts=\r\n"
        ));
        is_unused_slot(&p, 20)
    };
    assert!(placeholder("設定20") && placeholder("Set 20"));
    assert!(!placeholder("Set 21") && !placeholder("Mine"));
}

#[test]
fn only_a_default_name_of_a_type_is_converted() {
    assert_eq!(
        convert_type_name("基本", Japanese, English),
        Some("Default")
    );
    assert_eq!(
        convert_type_name("Default", English, Japanese),
        Some("基本")
    );
    assert_eq!(convert_type_name("私のタイプ", Japanese, English), None);
}
