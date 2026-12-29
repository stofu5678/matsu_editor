//! What the clipboard commands share: copy, cut and paste of the selection or of the row.
//!
//! Sakura: `sakura_core/cmd/CViewCommander_Clipboard.cpp` (`Command_CUT`, `Command_COPY`,
//! `Command_PASTE`, `Command_INSTEXT`, `Command_COPYLINES*`), `CEditView::CopyCurLine` and
//! `CEditView::GetSelectedData` in `sakura_core/view/CEditView_Command.cpp` and `CEditView.cpp`,
//! `CViewCommander::ConvertEol` in `sakura_core/cmd/CViewCommander.cpp`.
//!
//! Three of the settings that these functions read in Sakura (`m_Common.m_sEdit`) come from
//! [`crate::edit_options`] (Sakura's defaults, `sakura_core/env/CShareData.cpp`, `InitShareData`,
//! until the application sets them); the others are constants.

use matsu_core::buffer::{Eol, Pos};
use matsu_core::model::eol_text;

use super::CommandContext;
use crate::clipboard::{
    ClipData, ClipKind, RangeWork, copy_limit, too_big_message, too_big_to_work_on_message,
};
use crate::command::{CommandError, Result};

/// `bEnableNoSelectCopy`: copy and cut without a selection take the row. Default on.
fn enable_no_select_copy() -> bool {
    crate::edit_options::get().enable_no_select_copy
}
/// `bEnableLineModePaste`: a copy of a row is pasted at the start of the row. Default on.
fn enable_line_mode_paste() -> bool {
    crate::edit_options::get().enable_line_mode_paste
}
/// `bConvertEOLPaste`: paste converts the line endings to the document's. Default off.
fn convert_eol_paste() -> bool {
    crate::edit_options::get().convert_eol_paste
}
/// `bAutoColumnPaste` (`bAutoColmnPaste` in the file): the text of a box copy is pasted as a box.
/// Default on.
fn auto_column_paste() -> bool {
    crate::edit_options::get().auto_column_paste
}
/// `m_szInyouKigou`: the quote of `F_COPYLINESASPASSAGE` (`m_sFormat`). Default `"> "`.
pub(crate) const QUOTE: &str = "> ";

/// The bits of the argument of `F_PASTE` (`Command_PASTE`): the macro can force each setting.
pub(crate) mod paste_option {
    /// Convert the line endings.
    pub const CONVERT_EOL: i64 = 0x01;
    /// Do not convert the line endings.
    pub const KEEP_EOL: i64 = 0x02;
    /// Paste a row copy at the start of the row.
    pub const LINE_MODE: i64 = 0x04;
    /// Paste a row copy at the caret.
    pub const NO_LINE_MODE: i64 = 0x08;
    /// Paste the text of a box copy as a box.
    pub const BOX: i64 = 0x10;
    /// Paste the text of a box copy as normal text.
    pub const NO_BOX: i64 = 0x20;
}

/// Whether `c` ends a line (Sakura: `WCODE::IsLineDelimiter(c, bEnableExtEol)`). `ext_eol` counts
/// U+0085, U+2028 and U+2029: for text of the document it is the setting of the document, as the
/// buffer treats them; for text from the clipboard it is the setting now.
fn is_eol_char(c: char, ext_eol: bool) -> bool {
    matches!(c, '\r' | '\n') || (ext_eol && matches!(c, '\u{85}' | '\u{2028}' | '\u{2029}'))
}

/// Replaces every line ending in `text` with `eol`. `extended` also counts U+0085, U+2028 and
/// U+2029 as line endings (Sakura: `m_bEnableExtEol`, off by default, for paste; a selection
/// taken from the document only has the endings the document counts).
pub(crate) fn convert_eols(text: &str, eol: &str, extended: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str(eol);
            }
            '\n' => out.push_str(eol),
            '\u{85}' | '\u{2028}' | '\u{2029}' if extended => out.push_str(eol),
            _ => out.push(c),
        }
    }
    out
}

/// Whether the text of the range `start..end` of the document ends with a line ending: it ends at
/// the start of a later line. This reads the endings the document has (Sakura copies with the
/// ending recorded in each line, `CDocLine::m_cEol`), not the setting now.
fn ends_with_break(start: Pos, end: Pos) -> bool {
    end.col == 0 && end.line > start.line
}

impl CommandContext<'_> {
    /// The text from `from` to `to` with every line ending of the document replaced by `eol`
    /// (Sakura: `GetSelectedData` writes the new ending where the layout line has its own). The
    /// endings are the ones the document has, found by lines; characters that look like a line
    /// ending but are not one in this document (NEL, LS and PS with the setting off when the text
    /// was made) stay as they are.
    pub fn text_with_eol(&self, from: Pos, to: Pos, eol: &str) -> Result<String> {
        let doc = self.doc();
        let (from, to) = (doc.clamp_pos(from)?, doc.clamp_pos(to)?);
        let mut out = String::new();
        for line in from.line..=to.line {
            let start = if line == from.line { from.col } else { 0 };
            let end = if line == to.line { to.col } else { usize::MAX };
            out.push_str(&doc.text_between(Pos::new(line, start), Pos::new(line, end))?);
            if line < to.line {
                // The ending itself is what lies between the end of this line and the next one.
                let line_end = Pos::new(line, usize::MAX);
                if !doc
                    .text_between(line_end, Pos::new(line + 1, 0))?
                    .is_empty()
                {
                    out.push_str(eol);
                }
            }
        }
        Ok(out)
    }

    /// The text on the clipboard, or `None` if there is none. Fails if this context has no
    /// clipboard.
    pub fn clipboard_get(&mut self) -> Result<Option<ClipData>> {
        match self.clipboard.as_deref_mut() {
            Some(clipboard) => Ok(clipboard.get()),
            None => Err(CommandError::Unavailable("the clipboard")),
        }
    }

    /// Replaces the content of the clipboard. Returns `false` if it could not be written.
    /// Fails if this context has no clipboard.
    pub fn clipboard_set(&mut self, text: String, kind: ClipKind) -> Result<bool> {
        match self.clipboard.as_deref_mut() {
            Some(clipboard) => Ok(clipboard.set(ClipData { text, kind })),
            None => Err(CommandError::Unavailable("the clipboard")),
        }
    }

    /// Copies `text` and beeps if the clipboard refuses it (Sakura: `ErrorBeep()` after a failed
    /// `MySetClipboardData`). Returns whether it worked.
    fn copy_text(&mut self, text: String, kind: ClipKind) -> Result<bool> {
        let done = self.clipboard_set(text, kind)?;
        if !done {
            self.beep();
        }
        Ok(done)
    }

    /// The bytes that the selection takes in the document (for a box, those of the text of its
    /// rows), as the document holds them, counted from the positions and the line index without
    /// reading the text. The count of a box stops at `limit`. 0 without a selection.
    pub fn selection_bytes(&self, limit: usize) -> Result<usize> {
        let Some((from, to)) = self.selection() else {
            return Ok(0);
        };
        if self.cursor().is_box() {
            self.box_bytes(limit)
        } else {
            Ok(self.doc().raw_len_between(from, to)?)
        }
    }

    /// Refuses a copy or a cut that takes `bytes` bytes of the document or more
    /// ([`MAX_COPY_BYTES`](crate::clipboard::MAX_COPY_BYTES), ADR-0020): beeps, says so in a message box and fails with
    /// [`CommandError::Refused`], so that nothing is read, put on the clipboard or deleted.
    fn refuse_big_copy(&mut self, bytes: usize, cut: bool) -> Result<()> {
        if bytes < copy_limit() {
            return Ok(());
        }
        self.beep();
        self.changes.message_box = Some(too_big_message(bytes, cut));
        Err(CommandError::Refused("a selection that is too big to copy"))
    }

    /// Refuses `work` (as in [`too_big_to_work_on_message`]) that has to read `bytes` bytes of
    /// the document as one text, when `bytes` reaches the limit of a copy ([`copy_limit`],
    /// ADR-0020): beeps, says so in a message box and fails with [`CommandError::Refused`], so that
    /// nothing is read or changed. Only a document that is read by ranges is refused: the others
    /// are small enough to be held whole.
    pub(crate) fn refuse_big_work(&mut self, bytes: usize, work: RangeWork) -> Result<()> {
        if !self.doc().is_ranged() || bytes < copy_limit() {
            return Ok(());
        }
        self.beep();
        self.changes.message_box = Some(too_big_to_work_on_message(bytes, work));
        Err(CommandError::Refused("a range that is too big to work on"))
    }

    /// [`refuse_big_work`](Self::refuse_big_work) for the lines `first..end`: their bytes are
    /// counted from the line index with their line endings, without reading the text.
    pub(crate) fn refuse_big_lines(
        &mut self,
        first: usize,
        end: usize,
        work: RangeWork,
    ) -> Result<()> {
        if !self.doc().is_ranged() {
            return Ok(());
        }
        // the whole range, the line endings too (a line of only a line ending is bytes as well)
        let bytes = self
            .doc()
            .raw_len_between(Pos::new(first, 0), Pos::new(end, 0))?;
        self.refuse_big_work(bytes, work)
    }

    /// The text of the row that has the caret, with its line ending, or `None` if there is no row
    /// (the caret is on the empty line after a final line ending; Sakura: no layout there). A row
    /// of [`copy_limit`] bytes or more (a line that does not wrap) is refused
    /// ([`refuse_big_copy`](Self::refuse_big_copy)).
    fn caret_row_text(&mut self, cut: bool) -> Result<Option<(Pos, Pos, String)>> {
        let caret = self.caret();
        if caret.line >= self.doc().line_count() {
            return Ok(None);
        }
        // the row that the caret is drawn on (at the end of a wrapped row, the one before)
        let row = self.caret_row_pos()?;
        let start = self.layout().row_start(self.doc(), row)?;
        let end = match self.layout().next_row_start(self.doc(), row)? {
            Some(next) => next,
            None => self.layout().row_end(self.doc(), row)?,
        };
        self.refuse_big_copy(self.doc().raw_len_between(start, end)?, cut)?;
        let text = self.doc().text_between(start, end)?;
        Ok(Some((start, end, text)))
    }

    /// The selected text with the line endings changed to `eol` if given (Sakura:
    /// `GetSelectedData`), and how it is marked on the clipboard. A box selection gives the text
    /// of its rows, each followed by CRLF (see [`box_text`](Self::box_text)); `add_eol` does not
    /// apply to it, and `eol` only when it is LF or CR (the MATSU-only copies; Sakura's CRLF copy is
    /// CRLF anyway). `add_eol` (Sakura: `bAddCRLFWhenCopy`) ends every row that does not end the
    /// line, a wrapped row, with the line ending of the document or `eol`.
    fn selected_text(
        &mut self,
        eol: Option<Eol>,
        add_eol: bool,
        cut: bool,
    ) -> Result<Option<(String, ClipKind)>> {
        let Some((from, to)) = self.selection() else {
            return Ok(None);
        };
        // Before any text is read: a selection of a huge file is a range, the string is not.
        self.refuse_big_copy(self.selection_bytes(copy_limit())?, cut)?;
        if self.cursor().is_box() {
            // Sakura: CRLF whatever `neweol` is. LF and CR copies (MATSU-only) use their ending.
            let eol = match eol {
                Some(eol @ (Eol::Lf | Eol::Cr)) => eol_text(eol),
                _ => "\r\n",
            };
            return Ok(self
                .box_text_with_eol(eol)?
                .map(|text| (text, ClipKind::Box)));
        }
        if add_eol {
            let text = self.text_with_row_endings(from, to, eol)?;
            return Ok(Some((text, ClipKind::Normal)));
        }
        let text = match eol {
            Some(eol) => self.text_with_eol(from, to, eol_text(eol))?,
            None => self.doc().text_between(from, to)?,
        };
        Ok(Some((text, ClipKind::Normal)))
    }

    /// The text from `from` to `to` where every row that the selection takes to its end gets a
    /// line ending if it has none (Sakura: the `bAddCRLFWhenCopy` part of `GetSelectedData`).
    /// Rows without text are left out, as there.
    fn text_with_row_endings(&self, from: Pos, to: Pos, eol: Option<Eol>) -> Result<String> {
        let new_line = eol_text(eol.unwrap_or_else(|| self.new_line()));
        let mut out = String::new();
        let mut row = self.layout().row_start(self.doc(), from)?;
        while row < to {
            let next = self.layout().next_row_start(self.doc(), row)?;
            let row_end = match next {
                Some(next) => next,
                None => self.layout().row_end(self.doc(), row)?,
            };
            let (start, end) = (from.max(row), to.min(row_end));
            if start < end {
                if end == row_end && !ends_with_break(start, end) {
                    out.push_str(&self.doc().text_between(start, end)?);
                    out.push_str(new_line);
                } else if let Some(eol) = eol {
                    out.push_str(&self.text_with_eol(start, end, eol_text(eol))?);
                } else {
                    out.push_str(&self.doc().text_between(start, end)?);
                }
            }
            match next {
                Some(next) => row = next,
                None => break,
            }
        }
        Ok(out)
    }

    /// `Command_COPY`: copies the selection, or the row if nothing is selected. `eol` changes the
    /// line endings of the copy (`F_COPY_CRLF`). `add_eol` ends the rows that wrap with a line
    /// ending (`F_COPY_ADDCRLF`; Sakura's `bAddCRLFWhenCopy`, off by default). A box is copied as
    /// a box.
    pub fn copy(&mut self, eol: Option<Eol>, add_eol: bool) -> Result<()> {
        // `HandleCommand` passes `bAddCRLFWhenCopy` to `Command_COPY` for F_COPY and F_COPY_CRLF;
        // F_COPY_ADDCRLF always adds.
        let options = crate::edit_options::get();
        let add_eol = add_eol || options.add_crlf_when_copy;
        // Sakura clears the selection lock (`m_bSelectingLock`) at the end of a copy that went
        // through, so the next plain move drops the selection instead of extending it
        // (`Command_COPY`, "選択範囲の後片付け"; `bIgnoreLockAndDisable` is false for every
        // copy command).
        if self.copy_selection_or_row(eol, add_eol)? {
            self.cursor.set_selecting_lock(false);
            // `bCopyAndDisablSelection`: the selection goes after a copy that went through
            // (`Command_COPY`, the same clean-up).
            if options.copy_and_disable_selection && self.selection().is_some() {
                self.end_box_in_place()?;
            }
        }
        Ok(())
    }

    /// The copy of `copy`; `true` if it reached the clean-up of `Command_COPY`.
    fn copy_selection_or_row(&mut self, eol: Option<Eol>, add_eol: bool) -> Result<bool> {
        if self.selection().is_none() {
            if !enable_no_select_copy() {
                return Ok(false); // Sakura: nothing, not even a beep
            }
            // `CopyCurLine`: no row, no copy and no beep.
            if let Some((start, end, mut text)) = self.caret_row_text(false)? {
                if let Some(eol) = eol {
                    text = self.text_with_eol(start, end, eol_text(eol))?;
                }
                // A row that wraps has no line ending: `CopyCurLine` adds CRLF, or the ending
                // that was asked for.
                if add_eol && !ends_with_break(start, end) {
                    text.push_str(eol.map_or("\r\n", eol_text));
                }
                let kind = if enable_line_mode_paste() {
                    ClipKind::Line
                } else {
                    ClipKind::Normal
                };
                self.copy_text(text, kind)?;
            }
            return Ok(true);
        }
        match self.selected_text(eol, add_eol, false)? {
            Some((text, kind)) => self.copy_text(text, kind),
            None => Ok(false),
        }
    }

    /// `Command_CUT`: copies the selection and deletes it. Without a selection it cuts the row.
    /// A box is cut as a box.
    pub fn cut(&mut self) -> Result<()> {
        self.refuse_in_view_mode()?;
        if self.selection().is_none() {
            if !enable_no_select_copy() {
                return Ok(());
            }
            return self.cut_row();
        }
        // `Command_CUT` passes `bAddCRLFWhenCopy` to `GetSelectedData` too.
        let add_eol = crate::edit_options::get().add_crlf_when_copy;
        let Some((text, kind)) = self.selected_text(None, add_eol, true)? else {
            return Ok(());
        };
        if self.copy_text(text, kind)? {
            self.delete_selection()?;
        }
        Ok(())
    }

    /// `Command_CUT_LINE`: copies the row of the caret and deletes it. Beeps with a selection
    /// and when there is no row.
    pub fn cut_row(&mut self) -> Result<()> {
        self.refuse_in_view_mode()?;
        let Some((start, end, mut text)) = self.caret_row_text(true)? else {
            self.beep();
            return Ok(());
        };
        if self.selection().is_some() {
            self.beep();
            return Ok(());
        }
        // `Command_CUT_LINE` passes `bAddCRLFWhenCopy` to `CopyCurLine`.
        if crate::edit_options::get().add_crlf_when_copy && !ends_with_break(start, end) {
            text.push_str("\r\n");
        }
        let kind = if enable_line_mode_paste() {
            ClipKind::Line
        } else {
            ClipKind::Normal
        };
        // `CopyCurLine` beeps when the clipboard fails, and the row is deleted anyway.
        self.copy_text(text, kind)?;
        // The same as `F_DELETE_LINE`: the caret keeps its display column on the row that
        // takes the place of the deleted one.
        let col = self.caret_row_x()?;
        self.delete_range(start, end)?;
        if start.line < self.doc().line_count() {
            let pos = self.layout().pos_at_x(self.doc(), start, col)?;
            self.move_caret(pos, false)?;
        }
        Ok(())
    }

    /// `Command_LineCutToStart`: cuts from the start of the line to the caret.
    pub fn cut_to_line_start(&mut self) -> Result<()> {
        self.refuse_in_view_mode()?;
        if self.selection().is_some() {
            return self.cut();
        }
        let caret = self.caret();
        let start = Pos::new(caret.line, 0);
        if caret.line >= self.doc().line_count() || caret == start {
            self.beep();
            return Ok(());
        }
        // Before the selection is made: a refused cut leaves the caret and the selection as they
        // were.
        self.refuse_big_copy(self.doc().raw_len_between(start, caret)?, true)?;
        self.select_range(start, caret)?;
        self.cut()
    }

    /// `Command_LineCutToEnd`: cuts from the caret to the end of the text of the line.
    pub fn cut_to_line_end(&mut self) -> Result<()> {
        self.refuse_in_view_mode()?;
        if self.selection().is_some() {
            return self.cut();
        }
        let caret = self.caret();
        // The length from the line index: a very long line is not decoded to find its end.
        let Some(len) = self.doc().line_len(caret.line)? else {
            self.beep();
            return Ok(());
        };
        let end = Pos::new(caret.line, len);
        if caret.col >= end.col {
            self.beep();
            return Ok(());
        }
        self.refuse_big_copy(self.doc().raw_len_between(caret, end)?, true)?;
        self.select_range(caret, end)?;
        self.cut()
    }

    /// `CEditView::CopySelectedAllLines`: widens the selection to whole rows and copies them,
    /// each with the quote and the line number if asked. Nothing happens without a selection.
    pub fn copy_selected_lines(&mut self, quote: Option<&str>, numbered: bool) -> Result<()> {
        let Some((from, to)) = self.selection() else {
            return Ok(());
        };
        // From the start of the first row to the start of the row after the last one. A
        // selection that ends at the start of a row does not take that row, but a box takes the
        // row of its last corner whatever the column (`IsBoxSelecting()`); the copy then is of
        // whole rows, the box is gone (`DisableSelectArea`). Past the last row the end of the
        // document counts (`GetAdjustCursorPos`).
        let is_box = self.cursor().is_box();
        let from = self.layout().row_start(self.doc(), from)?;
        let to = if is_box || to > self.layout().row_start(self.doc(), to)? {
            match self.layout().next_row_start(self.doc(), to)? {
                Some(next) => next,
                None => self.layout().row_end(self.doc(), to)?,
            }
        } else {
            to
        };
        // Refused before the selection changes: the copy of rows takes the text between the
        // widened ends.
        self.refuse_big_copy(self.doc().raw_len_between(from, to)?, false)?;
        self.select_range(from, to)?;

        // The width of the line numbers: `DetectWidthOfLineNumberArea_calculate(layoutMgr, true)`
        // (the digits of the number of rows, at least the type's `nLineNumWidth`, plus the blank
        // that the line number area has) and one more (`GetSelectedData`).
        let width = if numbered {
            let least = self.input_options().line_num_width;
            self.row_count()?.to_string().len().max(least) + 2
        } else {
            0
        };
        // `nLineNum + 1`: the number of the row, counted from the start of the document.
        let mut number = if numbered {
            self.layout().row_index(self.doc(), from)? + 1
        } else {
            0
        };
        let new_line = eol_text(self.new_line());
        // An empty quote adds nothing but still counts for the line ending (`nullptr != pszQuote`).
        let has_quote = quote.is_some();
        let add_eol = has_quote || numbered || crate::edit_options::get().add_crlf_when_copy;
        let quote = quote.filter(|q| !q.is_empty());
        let mut out = String::new();
        let mut pos = from;
        while pos < to {
            let end = match self.layout().next_row_start(self.doc(), pos)? {
                Some(next) => next,
                None => self.layout().row_end(self.doc(), pos)?,
            };
            if end <= pos {
                break;
            }
            let text = self.doc().text_between(pos, end)?;
            // an empty row is skipped (`nIdxTo - nIdxFrom == 0`)
            if !text.is_empty() {
                if let Some(quote) = quote {
                    out.push_str(quote);
                }
                if numbered {
                    // Sakura numbers the rows of the layout, a wrapped line has several numbers.
                    let label = format!(" {number}:");
                    out.push_str(&format!("{label:>width$}"));
                }
                out.push_str(&text);
                // A row that does not end the line (the last line, or a wrapped row) gets a
                // line ending when it is quoted or numbered, or with `bAddCRLFWhenCopy`.
                if !ends_with_break(pos, end) && add_eol {
                    out.push_str(new_line);
                }
            }
            pos = end;
            number += 1;
        }
        self.copy_text(out, ClipKind::Normal)?;
        Ok(())
    }

    /// The number of rows of the document (`CLayoutMgr::GetLineCount`): every row of every line.
    /// `Document::line_count` already leaves out the empty row after a final line ending, and a
    /// last line that wraps has several rows, so the count goes through the last row of the last line.
    fn row_count(&self) -> Result<usize> {
        let Some(last) = self.doc().line_count().checked_sub(1) else {
            return Ok(0);
        };
        let end = Pos::new(last, self.doc().line_len(last)?.unwrap_or(0));
        Ok(self.layout().row_index(self.doc(), end)? + 1)
    }

    /// `Command_PASTE`: pastes the clipboard text. `option` is the argument of `F_PASTE`
    /// (the bits of `paste_option`). A row copy goes to the start of the row, and the caret stays on the
    /// character it was on. Beeps when the clipboard has no text.
    pub fn paste(&mut self, option: i64) -> Result<()> {
        use paste_option::{CONVERT_EOL, KEEP_EOL, LINE_MODE, NO_LINE_MODE};
        let Some(clip) = self.clipboard_get()? else {
            self.beep();
            return Ok(());
        };
        let line_mode = if option & LINE_MODE != 0 {
            true
        } else if option & NO_LINE_MODE != 0 {
            false
        } else {
            enable_line_mode_paste()
        };
        let convert = if option & CONVERT_EOL != 0 {
            true
        } else if option & KEEP_EOL != 0 {
            false
        } else {
            convert_eol_paste()
        };
        let as_box = if option & paste_option::BOX != 0 {
            true
        } else if option & paste_option::NO_BOX != 0 {
            false
        } else {
            auto_column_paste()
        };
        // The text of a box copy is pasted as a box (`Command_PASTE`, `bAutoColumnPaste`). The
        // line endings are not converted.
        if as_box && clip.kind == ClipKind::Box {
            return self.paste_box(&clip.text);
        }
        let new_line = eol_text(self.new_line());
        // `CViewCommander::ConvertEol` and `Command_PASTE` read the setting, not the document.
        let ext_eol = crate::edit_options::get().ext_eol;
        let mut text = clip.text;
        // A row copy of a wrapped row does not end with a line ending; add one.
        let by_line = line_mode && clip.kind == ClipKind::Line;
        if by_line && !text.is_empty() && !text.ends_with(|c| is_eol_char(c, ext_eol)) {
            text.push_str(new_line);
        }
        if convert {
            text = convert_eols(&text, new_line, ext_eol);
        }
        // With a box selected the first line goes into every row of the box, a row copy too
        // (`Command_INSTEXT`).
        if !by_line || (self.cursor().is_box() && self.cursor().has_selection()) {
            self.insert_text(&text)?;
            return Ok(());
        }
        // Sakura deletes the selection, goes to the start of the row, inserts, and comes back
        // to the character the caret was on.
        self.delete_selection()?;
        self.cursor.clear_selection();
        let caret = self.caret();
        let row = self.layout().row_start(self.doc(), self.caret_row_pos()?)?;
        let delta = caret.col.saturating_sub(row.col);
        let edit = self.replace(row, row, &text)?;
        self.move_caret(Pos::new(edit.end.line, edit.end.col + delta), false)
    }

    /// The full path of the document, or `None` with a beep if it has no file.
    pub fn path_text(&mut self) -> Option<String> {
        let path = self.path().map(|p| p.to_string_lossy().into_owned());
        if path.is_none() {
            self.beep();
        }
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_eols_joins_crlf_into_one() {
        assert_eq!(convert_eols("a\r\nb\rc\nd", "\n", false), "a\nb\nc\nd");
        assert_eq!(convert_eols("a\nb", "\r\n", false), "a\r\nb");
        assert_eq!(convert_eols("a\r\n\r\nb", "\r", false), "a\r\rb");
    }

    #[test]
    fn convert_eols_extended_endings_are_optional() {
        assert_eq!(
            convert_eols("a\u{85}b\u{2028}c", "\n", false),
            "a\u{85}b\u{2028}c"
        );
        assert_eq!(
            convert_eols("a\u{85}b\u{2028}c\u{2029}", "\n", true),
            "a\nb\nc\n"
        );
    }
}
