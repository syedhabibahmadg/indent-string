#![forbid(unsafe_code)]

/// Indents lines using indent-string's JavaScript line and replacement rules.
pub fn indent_string(input: &str, count: usize, indent: &str, include_empty: bool) -> String {
    let replacement = indent.repeat(count);
    let mut output = String::with_capacity(input.len());
    let mut line_start = 0;
    let mut chars = input.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if !matches!(ch, '\r' | '\n' | '\u{2028}' | '\u{2029}') {
            continue;
        }
        let mut next_start = index + ch.len_utf8();
        if ch == '\r' && chars.next_if(|(_, next)| *next == '\n').is_some() {
            next_start += 1;
        }
        if include_empty || !input[line_start..index].chars().all(js_whitespace) {
            append_replacement(&mut output, &replacement, input, line_start);
        }
        output.push_str(&input[line_start..next_start]);
        line_start = next_start;
    }
    if include_empty || !input[line_start..].chars().all(js_whitespace) {
        append_replacement(&mut output, &replacement, input, line_start);
    }
    output.push_str(&input[line_start..]);
    output
}

fn js_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\t' | '\u{b}' | '\u{c}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

fn append_replacement(output: &mut String, replacement: &str, input: &str, start: usize) {
    let mut rest = replacement;
    while let Some((prefix, suffix)) = rest.split_once('$') {
        output.push_str(prefix);
        rest = suffix;
        match suffix.as_bytes().first() {
            Some(b'$') => output.push('$'),
            Some(b'&') => {}
            Some(b'\x60') => output.push_str(&input[..start]),
            Some(b'\'') => output.push_str(&input[start..]),
            _ => {
                output.push('$');
                continue;
            }
        }
        rest = &rest[1..];
    }
    output.push_str(rest);
}

#[cfg(test)]
mod tests {
    use super::indent_string;

    #[test]
    fn matches_upstream_cases() {
        for (input, count, indent, empty, expected) in [
            ("", 1, " ", true, " "),
            ("a\r\n\r\nb\r\n", 1, " ", true, " a\r\n \r\n b\r\n "),
            (
                "a\n\u{feff}\r\nb\u{2028}c\u{2029}",
                1,
                " ",
                false,
                " a\n\u{feff}\r\n b\u{2028} c\u{2029}",
            ),
            ("\u{85}\rfoo", 2, "ab", false, "abab\u{85}\rababfoo"),
            ("abc", 1, "a$&b$$$1", false, "ab$$1abc"),
            ("a\nb", 1, "$\x60<$'>", false, "<a\nb>a\na\n<b>b"),
            ("a\n", 0, "$'", true, "a\n"),
        ] {
            assert_eq!(indent_string(input, count, indent, empty), expected);
        }
    }
}
