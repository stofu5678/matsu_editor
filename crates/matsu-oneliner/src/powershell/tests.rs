use super::*;

#[test]
fn base64_matches_rfc_4648() {
    for (input, expected) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(input.as_bytes()), expected, "{input:?}");
    }
    assert_eq!(base64(&[0xFB, 0xFF, 0xFE]), "+//+");
}

/// Reads an encoded command back: Base64, then UTF-16LE.
fn decode(encoded: &str) -> String {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => unreachable!("not Base64: {}", c as char),
    };
    let mut bytes = Vec::new();
    let data = encoded.trim_end_matches('=').as_bytes();
    for group in data.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in group.iter().enumerate() {
            n |= u32::from(value(c)) << (18 - 6 * i);
        }
        let count = group.len() - 1;
        for i in 0..count {
            bytes.push((n >> (16 - 8 * i)) as u8);
        }
    }
    let units: Vec<u16> = bytes
        .chunks(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    String::from_utf16(&units).unwrap()
}

#[test]
fn the_encoded_command_is_the_script_in_utf16le() {
    for line in ["$input | Sort-Object", "日本語 😀 'quoted' \"double\"", ""] {
        assert_eq!(
            decode(&encoded_command(line, TextFor::Line)),
            script(line, TextFor::Line),
            "{line:?}"
        );
    }
}

#[test]
fn the_script_has_windows_line_breaks_only() {
    let text = script("a\nb\r\nc", TextFor::Line);
    assert!(!text.replace("\r\n", "").contains('\n'));
    assert!(!text.replace("\r\n", "").contains('\r'));
}

#[test]
fn the_prelude_sets_utf8_without_a_bom_and_reads_with_the_console() {
    for needed in [
        "[Console]::InputEncoding = New-Object System.Text.UTF8Encoding $false",
        "[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false",
        "$OutputEncoding = New-Object System.Text.UTF8Encoding $false",
        "[Console]::In.ReadToEnd()",
        "$ProgressPreference = 'SilentlyContinue'",
        "$PSStyle.OutputRendering = 'PlainText'",
    ] {
        assert!(PRELUDE.contains(needed), "{needed}");
    }
    // `$input` reads in the code page of the start: the script must not read it itself
    assert!(!PRELUDE.contains("$input"));
}

#[test]
fn the_epilogue_keeps_the_code_of_a_native_program() {
    assert!(EPILOGUE.contains("exit $__matsu_code"));
    assert!(EPILOGUE.contains("$global:LASTEXITCODE"));
    assert!(EPILOGUE.contains("exit 1"));
    // `$?` is lost by a `return` in the line and wrong after a native program's standard error
    assert!(!EPILOGUE.contains("$?"));
    assert!(EPILOGUE.contains("Out-Default"));
}

#[test]
fn the_line_is_carried_as_base64_and_never_as_code() {
    for line in [
        "Get-Date",
        "'quoted' \"double\" `tick $x",
        "日本語 😀",
        "a\nb",
    ] {
        let text = script(line, TextFor::Line).replace("\r\n", "\n");
        assert!(
            text.contains(&format!("FromBase64String('{}')", base64(line.as_bytes()))),
            "{line:?}"
        );
        if line.len() > 8 {
            assert!(!text.contains(line), "{line:?}");
        }
    }
}

#[test]
fn the_script_has_the_parts_in_order_and_no_placeholder() {
    let text = script("Get-Date", TextFor::Line).replace("\r\n", "\n");
    let at = |needle: &str| text.find(needle).unwrap_or_else(|| panic!("{needle}"));
    assert!(at(PRELUDE) < at("FromBase64String"));
    assert!(at("FromBase64String") < at(DECIDE));
    assert!(at(DECIDE) < at(RUN));
    assert!(at(RUN) < at("Out-Default"));
    assert!(text.contains(HINT.text()));
    assert!(!text.contains("@@HINT@@"));
    for language in matsu_i18n::Language::ALL {
        // PowerShell takes the typographic ones for a quote too
        let hint = HINT.text_for(language);
        assert!(!hint.contains(['\'', '‘', '’', '‚', '‛']), "{hint}");
    }
}

#[test]
fn the_filter_names_are_lower_case_and_listed_once() {
    let mut seen = std::collections::HashSet::new();
    for name in FILTERS {
        assert_eq!(*name, name.to_lowercase());
        assert!(seen.insert(*name), "{name}");
        assert!(
            script("x", TextFor::Line).contains(&format!("'{name}'")),
            "{name}"
        );
    }
}

#[test]
fn the_decision_is_made_by_the_parser_of_powershell() {
    for needed in [
        "[System.Management.Automation.Language.Parser]::ParseInput(",
        "VariablePath.UserPath -imatch '^((local|script|global|private):)?input$'",
        "[scriptblock]::Create($__matsu_text)",
        "$__matsu_line.Insert($__matsu_offset, '$input | ')",
        "StaticParameterBinder]::BindCommand(",
    ] {
        assert!(DECIDE.contains(needed) || RUN.contains(needed), "{needed}");
    }
    // the hint flag is set outside the script block of the line
    assert!(!RUN.contains("__matsu_hint"));
}

#[test]
fn only_a_text_for_a_program_adds_the_rule_for_programs() {
    let part = DECIDE_PROGRAM.replace('\n', "\r\n");
    for line in ["claude -p", "Sort-Object", "$input | jq ."] {
        let plain = script(line, TextFor::Line);
        let program = script(line, TextFor::Program);
        assert!(!plain.contains(&part), "{line}");
        assert_eq!(program.replacen(&part, "", 1), plain, "{line}");
        // the rule comes after the one of the filters and before the block is made
        let at = program.find(&part).unwrap();
        assert!(program.find("$__matsu_filters -contains").unwrap() < at);
        assert!(at < program.find("[scriptblock]::Create(").unwrap());
    }
}

#[test]
fn the_rule_for_programs_lets_powershell_say_what_the_command_is() {
    for needed in [
        "@('Unknown', 'Ampersand') -contains $__matsu_cmd.InvocationOperator",
        "InvokeCommand.GetCommand($__matsu_name, 'All')",
        "@('Application', 'ExternalScript') -contains $__matsu_found.CommandType",
        "$__matsu_found.ResolvedCommand",
    ] {
        assert!(DECIDE_PROGRAM.contains(needed), "{needed}");
    }
}

#[test]
fn the_longest_line_fits_the_command_line_of_windows() {
    // a command of the settings has less than 1024 UTF-16 units; CreateProcess takes 32,767 characters
    let line = "あ".repeat(1023);
    assert!(encoded_command(&line, TextFor::Program).len() < 32_000);
}
