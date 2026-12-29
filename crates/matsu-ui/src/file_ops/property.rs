//! The text of the file property dialog (`F_PROPERTY_FILE`).
//!
//! Sakura: `CDlgProperty::SetData` (`sakura_core/dlg/CDlgProperty.cpp`) fills a read-only edit box;
//! the strings are `STR_DLGFLPROP_*` in `sakura_core/sakura_rc.rc`. Left out: the type of the
//! document ("設定のタイプ"), the number of commands run, the MS-DOS name and
//! the attributes that only Windows has (archive, hidden, system, ...). The read-only attribute
//! is shown on every OS.

use std::path::Path;
use std::time::SystemTime;

use chrono::{DateTime, Datelike, Local};
use matsu_i18n::tr;

/// What the file has on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiskInfo {
    pub size: u64,
    pub read_only: bool,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub accessed: Option<String>,
}

/// Everything the dialog shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PropertyInfo {
    /// The path of the file, or `None` for a document without one.
    pub path: Option<String>,
    pub encoding: String,
    pub bom: bool,
    /// The line ending the document writes, by name (`CRLF`).
    pub line_ending: String,
    pub lines: usize,
    /// The number of rows on the screen; `None` while a large document is still being laid out.
    pub rows: Option<usize>,
    pub view_mode: bool,
    pub modified: bool,
    /// The lock this editor holds on the file (`CFile::IsFileLocking`).
    pub lock: Option<matsu_platform::file_lock::ShareMode>,
    pub disk: Option<DiskInfo>,
}

/// `STR_DLGFLPROP_YMDHMS`: `2026年10月16日 09:05:03`.
pub(crate) fn format_time(t: &DateTime<Local>) -> String {
    tr!(
        "files-property-time",
        year = t.year(),
        month = t.month(),
        day = t.day(),
        time = t.format("%H:%M:%S").to_string(),
    )
}

fn local(t: SystemTime) -> String {
    format_time(&DateTime::<Local>::from(t))
}

/// Reads what the disk has about `path`. `None` if there is no such file (Sakura shows no file
/// information then either: `FindFirstFile` failed).
pub(crate) fn disk_info(path: &Path) -> Option<DiskInfo> {
    let meta = std::fs::metadata(path).ok()?;
    Some(DiskInfo {
        size: meta.len(),
        read_only: meta.permissions().readonly(),
        created: meta.created().ok().map(local),
        modified: meta.modified().ok().map(local),
        accessed: meta.accessed().ok().map(local),
    })
}

/// The text of the dialog. The line breaks are `\n`.
pub(crate) fn property_text(info: &PropertyInfo) -> String {
    // STR_DLGFLPROP_FILENAME
    let path = info.path.as_deref().unwrap_or("");
    let mut lines = vec![tr!("files-property-name", path = path)];
    // STR_DLGFLPROP_ENCODING and STR_DLGFLPROP_WITH_BOM
    let encoding = info.encoding.as_str();
    lines.push(if info.bom {
        tr!("files-property-encoding-bom", encoding = encoding)
    } else {
        tr!("files-property-encoding", encoding = encoding)
    });
    // Not in Sakura's dialog (it shows the encoding only); the line ending is on the status bar.
    lines.push(tr!("files-property-eol", name = info.line_ending.as_str()));
    // STR_DLGFLPROP_LINE_COUNT and STR_DLGFLPROP_LAYOUT_LINE
    lines.push(tr!("files-property-lines", count = info.lines));
    if let Some(rows) = info.rows {
        lines.push(tr!("files-property-rows", count = rows));
    }
    if info.view_mode {
        lines.push(tr!("files-property-view-mode").to_owned());
    }
    let modified = if info.modified {
        tr!("files-property-modified")
    } else {
        tr!("files-property-not-modified")
    };
    lines.push(modified.to_owned());
    if let Some(disk) = &info.disk {
        lines.push(String::new());
        // STR_DLGFLPROP_FILE_INFO
        lines.push(tr!("files-property-file-info").to_owned());
        // STR_DLGFLPROP_W_LOCK, _RW_LOCK and _NOT_LOCK
        lines.push(super::lock::property_line(info.lock).to_owned());
        let attributes = if disk.read_only {
            tr!("files-property-attributes-read-only")
        } else {
            tr!("files-property-attributes")
        };
        lines.push(attributes.to_owned());
        if let Some(time) = disk.created.as_deref() {
            lines.push(tr!("files-property-created", time = time));
        }
        if let Some(time) = disk.modified.as_deref() {
            lines.push(tr!("files-property-updated", time = time));
        }
        if let Some(time) = disk.accessed.as_deref() {
            lines.push(tr!("files-property-accessed", time = time));
        }
        lines.push(tr!("files-property-size", size = disk.size));
    }
    lines.push(String::new());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn info() -> PropertyInfo {
        PropertyInfo {
            path: Some("/p/日本語.txt".to_owned()),
            encoding: "SJIS".to_owned(),
            bom: false,
            line_ending: "CRLF".to_owned(),
            lines: 3,
            rows: Some(4),
            view_mode: false,
            modified: false,
            lock: None,
            disk: None,
        }
    }

    #[test]
    fn the_text_follows_sakuras_dialog() {
        assert_eq!(
            property_text(&info()),
            "ファイル名  /p/日本語.txt\n文字コード  SJIS\n改行コード  CRLF\n行数  3行\nレイアウト行数  4行\n変更されていません。\n"
        );
    }

    #[test]
    fn bom_view_mode_and_modified_are_told() {
        let text = property_text(&PropertyInfo {
            encoding: "UTF-8".to_owned(),
            bom: true,
            view_mode: true,
            modified: true,
            rows: None,
            ..info()
        });
        assert!(text.contains("文字コード  UTF-8 BOM 付\n"));
        assert!(text.contains("ビューモードで開いています。\n変更されています。\n"));
        assert!(!text.contains("レイアウト行数"));
    }

    #[test]
    fn a_document_without_a_file_has_an_empty_name_and_no_file_information() {
        let text = property_text(&PropertyInfo {
            path: None,
            ..info()
        });
        assert!(text.starts_with("ファイル名  \n"));
        assert!(!text.contains("ファイル情報"));
    }

    #[test]
    fn the_file_information_has_the_times_and_the_size() {
        let text = property_text(&PropertyInfo {
            disk: Some(DiskInfo {
                size: 1234,
                read_only: true,
                created: Some("2026年1月2日 03:04:05".to_owned()),
                modified: Some("2026年10月16日 23:59:59".to_owned()),
                accessed: None,
            }),
            ..info()
        });
        assert!(text.ends_with(
            "\n--ファイル情報-----------------\nあなたはこのファイルをロックしていません。\nファイル属性  /読み取り専用\n作成日時  2026年1月2日 03:04:05\n更新日時  2026年10月16日 23:59:59\nファイルサイズ  1234 バイト\n"
        ));
    }

    #[test]
    fn the_file_information_tells_the_lock() {
        use matsu_platform::file_lock::ShareMode;
        let disk = Some(DiskInfo {
            size: 1,
            read_only: false,
            created: None,
            modified: None,
            accessed: None,
        });
        let text = property_text(&PropertyInfo {
            lock: Some(ShareMode::DenyWrite),
            disk: disk.clone(),
            ..info()
        });
        assert!(text.contains("ファイル情報-----------------\nあなたはこのファイルを、他プロセスからの上書き禁止モードでロックしています。\nファイル属性"));
        let text = property_text(&PropertyInfo {
            lock: Some(ShareMode::DenyReadWrite),
            disk,
            ..info()
        });
        assert!(text.contains("他プロセスからの読み書き禁止モードでロックしています。\n"));
    }

    #[test]
    fn a_time_has_two_digit_clock_fields_and_plain_date_fields() {
        let t = Local.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
        assert_eq!(format_time(&t), "2026年1月2日 03:04:05");
    }

    #[test]
    fn the_disk_information_comes_from_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, "あい").unwrap();
        let disk = disk_info(&path).unwrap();
        assert_eq!(disk.size, 6);
        assert!(!disk.read_only);
        assert!(disk.modified.is_some());
        assert_eq!(disk_info(&dir.path().join("none.txt")), None);
    }
}
