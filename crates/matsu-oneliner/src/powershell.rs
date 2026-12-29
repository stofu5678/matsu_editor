//! The script that runs a one-liner in PowerShell (ADR-0029, decision 3).
//!
//! The arguments are `-NoProfile -NonInteractive -EncodedCommand <Base64 of UTF-16LE>`.
//! `-EncodedCommand` needs no quoting of the line, and unlike `-Command -` it leaves the standard
//! input to the text (`-Command -` reads the script from it). The script is
//! [`PRELUDE`], [`READ`], the line of the user (as Base64), [`DECIDE`], [`RUN`], [`EPILOGUE`]. For a text that is
//! meant for a program ([`TextFor::Program`]) [`READ`] comes after the decision, and only some lines get it (the last
//! item but one below).
//!
//! What it does, as measured on Windows PowerShell 5.1 (docs/poc/oneliner.md):
//!
//! * The encodings of the console and `$OutputEncoding` become UTF-8 without a BOM. The text is
//!   read with `[Console]::In.ReadToEnd()`: `$input` reads in the code page the process started
//!   with (CP932 on Japanese Windows) and a later change does not reach it.
//! * The line runs as a script block with the lines of the text as its pipeline input, so that
//!   `$input` in it is the lines. A text that ends with a line break has no empty last line;
//!   empty lines inside stay; no text is no line.
//! * `-EncodedCommand` makes PowerShell write its standard error as CLIXML (the `#< CLIXML`
//!   header and XML around every message), in the code page of the console, whatever
//!   `-OutputFormat` says. The streams of the line other than the output (error, warning,
//!   verbose, debug and information, which is what `Write-Host` writes) are therefore merged and
//!   written by the script itself to the standard error as plain text in UTF-8, and
//!   `$ProgressPreference` is silent (a progress record is CLIXML too). Anything of the host's own
//!   that is still written as CLIXML (a script that does not parse) is shown as it is.
//! * PowerShell 7 puts ANSI colors into tables even when its output goes to a pipe;
//!   `$PSStyle.OutputRendering` is set to `PlainText` (Windows PowerShell has no `$PSStyle`).
//! * The output objects are handed to `Out-Default` before the script ends, so that a table or a
//!   list is written whole (an `exit` right after the pipeline would cut it off).
//! * The exit code: `-Command` rounds the code of a native program to 0 or 1, so the script
//!   keeps the code of the last native program (`cmd /c exit 5` gives 5); else 1 when a command
//!   wrote an error that is not the standard error of a native program (a failing cmdlet, a
//!   `Write-Error`, a `throw`); else 0. `$?` is not used: it is false in Windows PowerShell 5.1 for
//!   a native program that merely writes to its standard error when the error stream is merged
//!   (as the script does), and a `return` in the line skips whatever the script puts after the
//!   line. A mid-line failure is therefore a failure even when a later command succeeds: the
//!   caller changes nothing and shows the error, which is the safe side for a filter.
//! * The line is not put into the script as code: it is carried as Base64 (UTF-8) and the script
//!   makes the script block of the line at run time with `[scriptblock]::Create`. That is so that
//!   PowerShell's own parser can look at the line first (the next two items), and so that the
//!   block starts with the text of the user (`param()`, `process { }`).
//! * A line whose first command only filters or reshapes its input (`ForEach-Object`,
//!   `Where-Object`, `Sort-Object`, ...: [`FILTERS`], with their aliases) is run as if it began
//!   with `$input | ` (decision of 2026-11-16: `ForEach-Object { $_.ToUpper() }` got no input and
//!   `$_` was null). Every other line gets no pipeline input, so that `Remove-Item` or
//!   `Get-ChildItem` never take the text as paths. The decision is made by the parser of
//!   PowerShell (`[System.Management.Automation.Language.Parser]::ParseInput`, in 5.1 and 7), not
//!   by looking at the text, which would keep missing its grammar (here-strings, comments,
//!   sub-expressions, quotes). The line is piped when its first statement is a pipeline whose
//!   first element is a command of the list, unless
//!   * the line uses the variable `$input` anywhere (the user reads the text himself),
//!   * the command is given an input itself: the first command is bound statically by
//!     PowerShell (`StaticParameterBinder.BindCommand`, in 3.0 and later), which resolves
//!     aliases (`-LP`, `-PSPath`), prefixes, switches and positions by the real rules, and
//!     `InputObject`, `Path` or `LiteralPath` is among the bound parameters (`Select-String`
//!     takes its file by position; `ConvertTo-Json x` takes `InputObject` by position),
//!   * the binding fails (an unknown or ambiguous parameter, too many arguments): the line fails
//!     anyway, and it is left as the user wrote it,
//!   * an argument is splatted (`@args`): what it holds is not known.
//!
//!   A line that does not parse is not piped; the messages of the parser go to the standard error
//!   and the exit code is 1. What the user sees (the log, `#CmdLine`) is the line as it was
//!   written; only the script block has the `$input | ` in front, inserted where the first
//!   statement starts (a `trap { }` before it stays in front: it is not in the statement list).
//! * When the text is meant for a program ([`TextFor::Program`], a send to a generative AI), the script reads the
//!   standard input only for a line that uses its `$input` (a block with an input of its own has another one, see
//!   [`READ_WHEN_USED`]), that is piped as a filter, or that is a block which can take
//!   pipeline input (`param()`, `begin { }`, `process { }`, `dynamicparam { }`) ([`READ_WHEN_USED`]). For every other
//!   line, a plain list of statements, it is left alone, and the program that reads it gets the bytes as they were
//!   sent, as in `sh`: a tool (`claude -p`), one after another statement (`$env:X = "1"; claude -p`), one that a
//!   script starts (the shims of npm). `$input | claude -p` works too, but there PowerShell writes the text: a line
//!   break of its own (CRLF on Windows) after every line and after the last one. `& { $input | claude -p }` gives the
//!   tool nothing, as PowerShell itself does: that `$input` is the empty one of the block. A one-liner
//!   ([`TextFor::Line`]) does not get this: its script reads everything first, and the user writes `$input | ` (decision of 2026-11-16).
//! * A line that does not use `$input`, was not piped like that and fails gets one more line on
//!   the standard error ([`HINT`]) that says the selection is read with `$input`. The standard
//!   error is shown in the output window and never goes into the document. A text for a program has no such line:
//!   the program could read the text, and `$input` would not help.

use matsu_i18n::{Key, key};

use crate::shell::TextFor;

/// What comes before the line of the user: the settings.
pub const PRELUDE: &str = r#"$ProgressPreference = 'SilentlyContinue'
try { if ($PSStyle) { $PSStyle.OutputRendering = 'PlainText' } } catch {}
try { [Console]::InputEncoding = New-Object System.Text.UTF8Encoding $false } catch {}
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false } catch {}
$OutputEncoding = New-Object System.Text.UTF8Encoding $false
$global:LASTEXITCODE = $null
$global:__matsu_other = $false
$global:__matsu_hint = $false
"#;

/// Reads the whole standard input into `$__matsu_lines`.
pub const READ: &str = r#"$__matsu_raw = [Console]::In.ReadToEnd().Replace("`r`n", "`n").Replace("`r", "`n")
if ($__matsu_raw.Length -eq 0) {
$__matsu_lines = [string[]]@()
} else {
if ($__matsu_raw.EndsWith("`n")) { $__matsu_raw = $__matsu_raw.Substring(0, $__matsu_raw.Length - 1) }
$__matsu_lines = [string[]]$__matsu_raw.Split([char]10)
}
"#;

/// The decision whether to pipe the text into the line, with PowerShell's parser. It needs
/// `$__matsu_line` (the line) and `$__matsu_filters` (the names of [`FILTERS`]) and leaves
/// `$__matsu_text` (the text of the script block) and `$global:__matsu_hint`.
pub const DECIDE: &str = r#"$__matsu_ns = 'System.Management.Automation.Language'
$__matsu_tokens = $null
$__matsu_errors = $null
$__matsu_ast = [System.Management.Automation.Language.Parser]::ParseInput($__matsu_line, [ref]$__matsu_tokens, [ref]$__matsu_errors)
if ($__matsu_errors.Count -gt 0) {
foreach ($__matsu_e in $__matsu_errors) { [Console]::Error.WriteLine($__matsu_e.Message + ' (' + $__matsu_e.Extent.Text + ')') }
exit 1
}
$__matsu_uses = $__matsu_ast.FindAll({ param($n) ($n -is [System.Management.Automation.Language.VariableExpressionAst]) -and ($n.VariablePath.UserPath -imatch '^((local|script|global|private):)?input$') }, $true).Count -gt 0
$__matsu_pipe = $false
$__matsu_end = $__matsu_ast.EndBlock
if ((-not $__matsu_uses) -and $__matsu_end -and $__matsu_end.Unnamed -and ($null -eq $__matsu_ast.ParamBlock) -and ($null -eq $__matsu_ast.BeginBlock) -and ($null -eq $__matsu_ast.ProcessBlock) -and ($null -eq $__matsu_ast.DynamicParamBlock) -and ($__matsu_end.Statements.Count -gt 0)) {
$__matsu_first = $__matsu_end.Statements[0]
if ($__matsu_first -is [System.Management.Automation.Language.PipelineAst]) {
$__matsu_cmd = $__matsu_first.PipelineElements[0]
if (($__matsu_cmd -is [System.Management.Automation.Language.CommandAst]) -and ($__matsu_cmd.InvocationOperator -eq 'Unknown')) {
$__matsu_name = $__matsu_cmd.GetCommandName()
if ($__matsu_name -and ($__matsu_filters -contains $__matsu_name.ToLowerInvariant())) {
$__matsu_pipe = $true
$__matsu_bind = $null
try { $__matsu_bind = [System.Management.Automation.Language.StaticParameterBinder]::BindCommand($__matsu_cmd, $true) } catch {}
if (($null -eq $__matsu_bind) -or ($__matsu_bind.BindingExceptions.Count -gt 0)) {
$__matsu_pipe = $false
} else {
foreach ($__matsu_k in $__matsu_bind.BoundParameters.Keys) { if (($__matsu_k -ieq 'InputObject') -or ($__matsu_k -ieq 'Path') -or ($__matsu_k -ieq 'LiteralPath')) { $__matsu_pipe = $false } }
foreach ($__matsu_el in $__matsu_cmd.CommandElements) { if (($__matsu_el -is [System.Management.Automation.Language.VariableExpressionAst]) -and $__matsu_el.Splatted) { $__matsu_pipe = $false } }
}
$__matsu_offset = $__matsu_first.Extent.StartOffset
}
}
}
}
$global:__matsu_hint = (-not $__matsu_uses) -and (-not $__matsu_pipe)
$__matsu_text = $__matsu_line
if ($__matsu_pipe) { $__matsu_text = $__matsu_line.Insert($__matsu_offset, '$input | ') }
"#;

/// What comes around [`READ`] after [`DECIDE`] when the text is meant for a program ([`TextFor::Program`]): only a line
/// that takes the text as its pipeline input has it read; see the module documentation. [`HINT`] is never for it.
///
/// A `$input` counts only when it is the one of the line, which holds the text. It is not when a block between it and
/// the line has an input of its own: what the command before it wrote, or nothing. As measured on PowerShell 7.6, that
/// is so for the body of a function or a filter, a block that is called or dot-sourced (`& { $input }`,
/// `. { $input }`), first in its pipeline or later, and a block that is given to `ForEach-Object`, `Where-Object`,
/// `Invoke-Command` or `Measure-Command`. A `$input` in any other place is the one of the line, or cannot be told from
/// the text, and counts:
///
/// * the default value of a parameter of a function or of a called block (it is worked out before the block gets its
///   input), and a method of a class,
/// * a calculated property (`select @{ n = 'x'; e = { $input } }`, `group { $input }`) and `{ $input }.Invoke()`,
/// * a block in a variable or given to any other command.
pub const READ_WHEN_USED: (&str, &str) = (
    "$global:__matsu_hint = $false
$__matsu_takes = $false
foreach ($__matsu_v in $__matsu_ast.FindAll({ param($n) ($n -is [System.Management.Automation.Language.VariableExpressionAst]) -and ($n.VariablePath.UserPath -imatch '^((local|script|global|private):)?input$') }, $true)) {
$__matsu_free = $true
$__matsu_b = $__matsu_v
for ($__matsu_p = $__matsu_v.Parent; $__matsu_p; $__matsu_p = $__matsu_p.Parent) {
$__matsu_o = $__matsu_p.Parent
if (($__matsu_p -is [System.Management.Automation.Language.ScriptBlockAst]) -and $__matsu_o) {
$__matsu_default = $__matsu_b -is [System.Management.Automation.Language.ParamBlockAst]
if ($__matsu_o -is [System.Management.Automation.Language.FunctionDefinitionAst]) {
if ((-not $__matsu_default) -and ($__matsu_o.Parent.GetType().Name -ne 'FunctionMemberAst')) { $__matsu_free = $false }
} elseif ($__matsu_o -is [System.Management.Automation.Language.ScriptBlockExpressionAst]) {
$__matsu_c = $__matsu_o.Parent
if ($__matsu_c -is [System.Management.Automation.Language.CommandParameterAst]) { $__matsu_c = $__matsu_c.Parent }
if ($__matsu_c -is [System.Management.Automation.Language.CommandAst]) {
if ([object]::ReferenceEquals($__matsu_c.CommandElements[0], $__matsu_o)) {
if (-not $__matsu_default) { $__matsu_free = $false }
} elseif (@('foreach-object', '%', 'foreach', 'where-object', '?', 'where', 'invoke-command', 'icm', 'measure-command') -contains $__matsu_c.GetCommandName()) { $__matsu_free = $false }
}
}
}
$__matsu_b = $__matsu_p
}
if ($__matsu_free) { $__matsu_takes = $true }
}
$__matsu_reads = $__matsu_takes -or $__matsu_pipe -or ($null -ne $__matsu_ast.ParamBlock) -or ($null -ne $__matsu_ast.BeginBlock) -or ($null -ne $__matsu_ast.ProcessBlock) -or ($null -ne $__matsu_ast.DynamicParamBlock)
if ($__matsu_reads) {
",
    "}\n",
);

/// Between the decision and the epilogue: the block of the line gets the text as its input.
pub const RUN: &str = r#"try {
$__matsu_block = [scriptblock]::Create($__matsu_text)
$__matsu_lines | & $__matsu_block"#;

/// [`RUN`] when the text is meant for a program: a block without a pipeline input leaves the standard input to the
/// programs in it.
pub const RUN_PROGRAM: &str = r#"try {
$__matsu_block = [scriptblock]::Create($__matsu_text)
& { if ($__matsu_reads) { $__matsu_lines | & $__matsu_block } else { & $__matsu_block } }"#;

/// What comes after the line of the user. `@@HINT@@` is replaced by [`HINT`].
pub const EPILOGUE: &str = r#" *>&1 | ForEach-Object { if ($_ -is [System.Management.Automation.ErrorRecord]) { if ($_.FullyQualifiedErrorId -notlike 'NativeCommandError*') { $global:__matsu_other = $true }; [Console]::Error.WriteLine($_.ToString()) } elseif ($_ -is [System.Management.Automation.WarningRecord]) { [Console]::Error.WriteLine('WARNING: ' + $_.Message) } elseif ($_ -is [System.Management.Automation.VerboseRecord]) { [Console]::Error.WriteLine('VERBOSE: ' + $_.Message) } elseif ($_ -is [System.Management.Automation.DebugRecord]) { [Console]::Error.WriteLine('DEBUG: ' + $_.Message) } elseif ($_ -is [System.Management.Automation.InformationRecord]) { [Console]::Error.WriteLine([string]$_.MessageData) } else { $_ } } | Out-Default
} catch { [Console]::Error.WriteLine($_.ToString()); if ($global:__matsu_hint) { [Console]::Error.WriteLine('@@HINT@@') }; exit 1 }
$__matsu_code = $global:LASTEXITCODE
if (($__matsu_code -is [int]) -and ($__matsu_code -ne 0)) { if ($global:__matsu_hint) { [Console]::Error.WriteLine('@@HINT@@') }; exit $__matsu_code }
if ($global:__matsu_other) { if ($global:__matsu_hint) { [Console]::Error.WriteLine('@@HINT@@') }; exit 1 }
exit 0
"#;

/// The hint written to the standard error when a line that does not use `$input` fails. The
/// epilogue has it where `@@HINT@@` is. It has no single quote in any language (the script writes it
/// in one).
pub const HINT: Key = key!("oneliner-powershell-hint");

/// The commands, and their aliases in Windows PowerShell 5.1 and PowerShell 7, that only filter or
/// reshape what they are piped, in lower case. A line whose first command is one of them is given
/// the text as its pipeline input (see the module documentation for the exceptions).
///
/// Left out on purpose:
///
/// * `Tee-Object` (`tee`), `Out-File`, `Export-*`, `Set-Content`, `Add-Content`: they write files.
/// * `Get-Content`, `Get-ChildItem`, `Remove-Item`, `Invoke-*`, and the like: they would take the
///   text as paths, URLs or commands.
/// * `Write-Output` (`echo`, `write`) and `Write-Host`: a line that starts with them has its own
///   argument, and the piped text would be a second input.
/// * `Compare-Object` (`compare`, `diff`): it needs `-ReferenceObject`, which is not the text.
/// * `Out-Null`, `Out-Host`, `Out-Default`: they drop or only show the input.
///
/// `sort` is an alias of `Sort-Object` in Windows PowerShell 5.1 and in PowerShell 7 on Windows.
/// In PowerShell 7 on Linux and macOS it is the program `sort`, which reads its standard input; it
/// is a filter either way, so the text is piped to it there too.
pub const FILTERS: &[&str] = &[
    "foreach-object",
    "%",
    "foreach",
    "where-object",
    "?",
    "where",
    "sort-object",
    "sort",
    "select-object",
    "select",
    "select-string",
    "sls",
    "group-object",
    "group",
    "measure-object",
    "measure",
    "get-unique",
    "gu",
    "format-table",
    "ft",
    "format-list",
    "fl",
    "format-wide",
    "fw",
    "format-custom",
    "fc",
    "out-string",
    "convertto-json",
    "convertto-csv",
    "convertfrom-json",
    "convertfrom-csv",
];

/// The whole script for `line`, whose text is meant for `text_for`. The line is inside it as Base64 of its UTF-8, so
/// it needs no quoting.
pub fn script(line: &str, text_for: TextFor) -> String {
    let mut text =
        String::with_capacity(PRELUDE.len() + DECIDE.len() + EPILOGUE.len() + line.len() * 2);
    text.push_str(PRELUDE);
    if text_for == TextFor::Line {
        text.push_str(READ);
    }
    text.push_str("$__matsu_line = [System.Text.Encoding]::UTF8.GetString([System.Convert]::FromBase64String('");
    text.push_str(&base64(line.as_bytes()));
    text.push_str("'))\n$__matsu_filters = @(");
    for (i, name) in FILTERS.iter().enumerate() {
        if i > 0 {
            text.push_str(", ");
        }
        text.push('\'');
        text.push_str(name);
        text.push('\'');
    }
    text.push_str(")\n");
    text.push_str(DECIDE);
    match text_for {
        TextFor::Line => text.push_str(RUN),
        TextFor::Program => {
            let (before, after) = READ_WHEN_USED;
            for part in [before, READ, after, RUN_PROGRAM] {
                text.push_str(part);
            }
        }
    }
    text.push_str(&EPILOGUE.replace("@@HINT@@", HINT.text()));
    // PowerShell takes either; the line breaks of Windows are what its own files have
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// The value of `-EncodedCommand` for `line`: the script as UTF-16LE in Base64.
pub fn encoded_command(line: &str, text_for: TextFor) -> String {
    let bytes: Vec<u8> = script(line, text_for)
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    base64(&bytes)
}

/// Base64 with `=` padding (RFC 4648), the form `-EncodedCommand` reads.
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = (u32::from(group[0]) << 16)
            | (u32::from(*group.get(1).unwrap_or(&0)) << 8)
            | u32::from(*group.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= group.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
