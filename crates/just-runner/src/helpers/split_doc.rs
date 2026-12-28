/// Split `header # doc` at the first `#` outside quotes.
pub(crate) fn split_doc(line: &str) -> (&str, &str) {
    let mut quote: Option<char> = None;
    let mut prev_ws = false;

    for (i, c) in line.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '#' && prev_ws => {
                return (line[..i].trim(), line[i + 1..].trim());
            }
            None => {}
        }
        prev_ws = c.is_whitespace();
    }

    (line.trim(), "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_doc() {
        assert_eq!(split_doc("foo a=1 # Print"), ("foo a=1", "Print"));
    }

    #[test]
    fn ignores_hash_inside_quotes() {
        assert_eq!(
            split_doc("foo a=\"x # y\" # Real doc"),
            ("foo a=\"x # y\"", "Real doc")
        );
    }

    #[test]
    fn no_doc() {
        assert_eq!(split_doc("foo"), ("foo", ""));
    }

    #[test]
    fn doc_keeps_inner_hashes() {
        assert_eq!(split_doc("foo # first # second"), ("foo", "first # second"));
    }

    #[test]
    fn hash_without_whitespace_is_not_doc() {
        assert_eq!(split_doc("foo#bar"), ("foo#bar", ""));
    }

    #[test]
    fn empty_and_whitespace_only() {
        assert_eq!(split_doc(""), ("", ""));
        assert_eq!(split_doc("   "), ("", ""));
        assert_eq!(split_doc("foo #"), ("foo", ""));
    }

    #[test]
    fn single_quoted_hash_is_ignored() {
        assert_eq!(split_doc("foo a='x # y' # Doc"), ("foo a='x # y'", "Doc"));
    }
}
