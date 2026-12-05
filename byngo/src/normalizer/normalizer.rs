use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

#[derive(Debug, Clone)]
struct Word {
    start: usize,
    end: usize,
    text: String,
}

fn is_word_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn separated_by_horizontal_whitespace(source: &[u8], left: &Word, right: &Word) -> bool {
    left.end < right.start
        && source[left.end..right.start]
            .iter()
            .all(|byte| *byte == b' ' || *byte == b'\t')
}

fn collect_words(source: &str) -> Vec<Word> {
    let bytes = source.as_bytes();
    let mut words = Vec::new();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'"' {
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index = (index + 2).min(bytes.len());
                } else if bytes[index] == b'"' {
                    index += 1;
                    break;
                } else {
                    index += 1;
                }
            }
            continue;
        }

        if bytes[index] == b'/' && index + 1 < bytes.len() {
            if bytes[index + 1] == b'/' {
                index += 2;
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
                continue;
            }

            if bytes[index + 1] == b'*' {
                index += 2;
                while index + 1 < bytes.len() {
                    if bytes[index] == b'*' && bytes[index + 1] == b'/' {
                        index += 2;
                        break;
                    }
                    index += 1;
                }
                continue;
            }
        }

        if is_word_start(bytes[index]) {
            let start = index;
            index += 1;

            while index < bytes.len() && is_word_byte(bytes[index]) {
                index += 1;
            }

            words.push(Word {
                start,
                end: index,
                text: source[start..index].to_string(),
            });
        } else {
            index += 1;
        }
    }

    words
}

fn previous_non_whitespace(source: &[u8], start: usize) -> Option<u8> {
    source[..start]
        .iter()
        .rev()
        .copied()
        .find(|byte| !byte.is_ascii_whitespace())
}

fn next_non_whitespace(source: &[u8], end: usize) -> Option<u8> {
    source[end..]
        .iter()
        .copied()
        .find(|byte| !byte.is_ascii_whitespace())
}

fn is_expression_end(byte: u8) -> bool {
    is_word_byte(byte) || matches!(byte, b')' | b'"')
}

fn is_expression_start(byte: u8) -> bool {
    is_word_start(byte) || byte.is_ascii_digit() || matches!(byte, b'(' | b'"' | b'-' | b'!')
}

fn is_operator_context(source: &[u8], start: usize, end: usize) -> bool {
    let previous = previous_non_whitespace(source, start);
    let next = next_non_whitespace(source, end);

    match (previous, next) {
        (Some(left), Some(right)) => {
            left != b'.' && right != b'(' && is_expression_end(left) && is_expression_start(right)
        }
        _ => false,
    }
}

fn matches(words: &[Word], source: &[u8], index: usize, expected: &[&str]) -> bool {
    if index + expected.len() > words.len() {
        return false;
    }

    for offset in 0..expected.len() {
        if words[index + offset].text != expected[offset] {
            return false;
        }

        if offset > 0
            && !separated_by_horizontal_whitespace(
                source,
                &words[index + offset - 1],
                &words[index + offset],
            )
        {
            return false;
        }
    }

    true
}

fn padded_replacement(length: usize, canonical: &str) -> String {
    let mut replacement = canonical.to_string();

    if replacement.len() < length {
        replacement.push_str(&" ".repeat(length - replacement.len()));
    }

    replacement
}

fn add_replacement(
    replacements: &mut Vec<(usize, usize, String)>,
    start: usize,
    end: usize,
    canonical: &str,
) {
    replacements.push((start, end, padded_replacement(end - start, canonical)));
}

fn source_location(source: &str, offset: usize) -> (usize, usize) {
    let prefix = &source[..offset];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;

    let column = prefix
        .rsplit('\n')
        .next()
        .map_or(1, |last_line| last_line.chars().count() + 1);

    (line, column)
}

fn is_statement_start(source: &[u8], start: usize) -> bool {
    let line_start = source[..start]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |position| position + 1);

    let prefix = &source[line_start..start];

    prefix.iter().all(|byte| byte.is_ascii_whitespace())
        || prefix
            .iter()
            .rev()
            .find(|byte| !byte.is_ascii_whitespace())
            .is_some_and(|byte| *byte == b'{')
}

/// Converts documented human-friendly S-Lang operators into canonical syntax.
///
/// Strings, comments, identifiers and qualified call names are not rewritten.
/// Replacements preserve byte offsets and line positions.
pub struct Normalizer;

impl Normalizer {
    pub fn normalize(source: &str) -> CompilerResult<String> {
        let words = collect_words(source);
        let bytes = source.as_bytes();

        // Reject only an actual expression-shaped "left is right" construct.
        for index in 1..words.len().saturating_sub(1) {
            if words[index].text == "is"
                && words[index + 1].text != "equal"
                && words[index + 1].text != "greater"
                && separated_by_horizontal_whitespace(bytes, &words[index - 1], &words[index])
                && separated_by_horizontal_whitespace(bytes, &words[index], &words[index + 1])
                && is_operator_context(bytes, words[index].start, words[index].end)
            {
                let (line, column) = source_location(source, words[index].start);

                return Err(CompilerError::new(format!(
                    "Intent: ambiguous expression '{} is {}'. Use an explicit operator (line {}, column {}).",
                    words[index - 1].text,
                    words[index + 1].text,
                    line,
                    column
                )));
            }
        }

        let mut replacements = Vec::new();
        let mut index = 0;

        while index < words.len() {
            // "set user to value" is accepted only at a statement boundary.
            if index + 2 < words.len()
                && words[index].text == "set"
                && is_statement_start(bytes, words[index].start)
                && is_word_start(words[index + 1].text.as_bytes()[0])
                && words[index + 2].text == "to"
                && separated_by_horizontal_whitespace(bytes, &words[index], &words[index + 1])
                && separated_by_horizontal_whitespace(bytes, &words[index + 1], &words[index + 2])
                && is_operator_context(bytes, words[index + 1].start, words[index + 2].end)
            {
                add_replacement(&mut replacements, words[index].start, words[index].end, "");
                add_replacement(
                    &mut replacements,
                    words[index + 2].start,
                    words[index + 2].end,
                    "= ",
                );
                index += 3;
                continue;
            }

            // "is equal to"
            if matches(&words, bytes, index, &["is", "equal", "to"])
                && is_operator_context(bytes, words[index].start, words[index + 2].end)
            {
                add_replacement(
                    &mut replacements,
                    words[index].start,
                    words[index + 2].end,
                    "==",
                );
                index += 3;
                continue;
            }

            // "is greater than"
            if matches(&words, bytes, index, &["is", "greater", "than"])
                && is_operator_context(bytes, words[index].start, words[index + 2].end)
            {
                add_replacement(
                    &mut replacements,
                    words[index].start,
                    words[index + 2].end,
                    ">",
                );
                index += 3;
                continue;
            }

            // "equals to"
            if matches(&words, bytes, index, &["equals", "to"])
                && is_operator_context(bytes, words[index].start, words[index + 1].end)
            {
                add_replacement(
                    &mut replacements,
                    words[index].start,
                    words[index + 1].end,
                    "==",
                );
                index += 2;
                continue;
            }

            // "equal to"
            if matches(&words, bytes, index, &["equal", "to"])
                && is_operator_context(bytes, words[index].start, words[index + 1].end)
            {
                add_replacement(
                    &mut replacements,
                    words[index].start,
                    words[index + 1].end,
                    "==",
                );
                index += 2;
                continue;
            }

            // "greater than"
            if matches(&words, bytes, index, &["greater", "than"])
                && is_operator_context(bytes, words[index].start, words[index + 1].end)
            {
                add_replacement(
                    &mut replacements,
                    words[index].start,
                    words[index + 1].end,
                    ">",
                );
                index += 2;
                continue;
            }

            // Single-word operators must have operands on both sides.
            if matches!(words[index].text.as_str(), "equals" | "becomes")
                && is_operator_context(bytes, words[index].start, words[index].end)
            {
                let canonical = if words[index].text == "equals" {
                    "=="
                } else {
                    "="
                };

                add_replacement(
                    &mut replacements,
                    words[index].start,
                    words[index].end,
                    canonical,
                );
            }

            index += 1;
        }

        let mut normalized = source.to_string();
        replacements.sort_by(|left, right| right.0.cmp(&left.0));

        for (start, end, replacement) in replacements {
            normalized.replace_range(start..end, &replacement);
        }

        Ok(normalized)
    }
}

#[cfg(test)]
mod tests {
    use super::Normalizer;

    #[test]
    fn normalizes_equality_variants() {
        for source in [
            "age equals 18",
            "age equals to 18",
            "age equal to 18",
            "age is equal to 18",
        ] {
            let normalized = Normalizer::normalize(source).unwrap();
            assert!(normalized.trim().starts_with("age =="), "{normalized:?}");
        }
    }

    #[test]
    fn normalizes_greater_than_variants() {
        for source in ["age greater than 18", "age is greater than 18"] {
            let normalized = Normalizer::normalize(source).unwrap();
            assert!(normalized.contains('>'), "{normalized:?}");
        }
    }

    #[test]
    fn normalizes_becomes_assignment() {
        let normalized = Normalizer::normalize("user becomes admin").unwrap();
        assert!(normalized.contains('='));
        assert!(!normalized.contains("becomes"));
    }

    #[test]
    fn normalizes_set_to_assignment() {
        let normalized = Normalizer::normalize("set user to admin").unwrap();
        assert!(normalized.trim().starts_with("user ="));
        assert!(!normalized.contains("set"));
        assert!(!normalized.contains("to"));
    }

    #[test]
    fn rejects_ambiguous_is_expression() {
        let error = Normalizer::normalize("user is admin").unwrap_err();
        assert!(error.to_string().contains("Intent: ambiguous"));
    }

    #[test]
    fn ambiguous_expression_reports_line_and_column() {
        let source = "let value = 1\nuser is admin";
        let error = Normalizer::normalize(source).unwrap_err();
        let diagnostic = error.to_string();

        assert!(diagnostic.contains("line 2, column 6"), "{diagnostic}");
        assert!(diagnostic.contains("ambiguous expression"), "{diagnostic}");
    }

    #[test]
    fn does_not_rewrite_qualified_function_names() {
        for source in [
            "math.equals(1)",
            "math.becomes(1)",
            "geometry.vector.greater(1)",
        ] {
            assert_eq!(Normalizer::normalize(source).unwrap(), source);
        }
    }

    #[test]
    fn does_not_rewrite_function_declarations_or_identifiers() {
        for source in [
            "function equals(value) { return value }",
            "let equals = 10",
            "let becomes_value = 10",
            "function greater(value) { return value }",
        ] {
            assert_eq!(Normalizer::normalize(source).unwrap(), source);
        }
    }

    #[test]
    fn does_not_rewrite_strings() {
        let source = r#"let message = "age equals 18 and user becomes admin""#;
        assert_eq!(Normalizer::normalize(source).unwrap(), source);
    }

    #[test]
    fn does_not_rewrite_line_comments() {
        let source = "let age = 18 // age equals 18";
        assert_eq!(Normalizer::normalize(source).unwrap(), source);
    }

    #[test]
    fn does_not_rewrite_block_comments() {
        let source = "/* age equals 18 */\nlet age = 18";
        assert_eq!(Normalizer::normalize(source).unwrap(), source);
    }

    #[test]
    fn preserves_source_length_and_line_positions() {
        let source = "age equals 18\nuser becomes admin";
        let normalized = Normalizer::normalize(source).unwrap();

        assert_eq!(source.len(), normalized.len());
        assert_eq!(
            source.matches('\n').count(),
            normalized.matches('\n').count()
        );
    }

    #[test]
    fn leaves_canonical_operators_unchanged() {
        let source = "age == 18\nuser = admin";
        assert_eq!(Normalizer::normalize(source).unwrap(), source);
    }
}
