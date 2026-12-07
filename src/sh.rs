//! Shell tokenizer and builtin detection skeleton.
//!
//! The tokenizer follows POSIX-ish quoting rules:
//!
//! - unquoted whitespace separates tokens;
//! - single quotes are literal;
//! - double quotes preserve whitespace, with backslash escaping `"`, `\`, `$`
//!   and a backtick;
//! - a backslash outside quotes escapes the next character (including spaces
//!   and newlines);
//! - `#` at the start of a token begins a comment until the end of the line.
//!
//! `$VAR`, globbing and pipelines are deliberately not expanded here.

use alloc::string::String;
use alloc::vec::Vec;

/// Tokenizer errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenizeError {
    /// A quote was opened but not closed.
    UnterminatedQuote(char),
    /// The input ended with an escape character.
    TrailingEscape,
}

/// Split `input` into shell words.
pub fn tokenize(input: &str) -> Result<Vec<String>, TokenizeError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    let mut chars = input.chars();

    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                if in_token {
                    tokens.push(core::mem::take(&mut current));
                    in_token = false;
                }
            }
            '\'' => {
                in_token = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(ch) => current.push(ch),
                        None => return Err(TokenizeError::UnterminatedQuote('\'')),
                    }
                }
            }
            '"' => {
                in_token = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(ch @ ('"' | '\\' | '$' | '`')) => current.push(ch),
                            Some('\n') => {}
                            Some(ch) => {
                                current.push('\\');
                                current.push(ch);
                            }
                            None => return Err(TokenizeError::TrailingEscape),
                        },
                        Some(ch) => current.push(ch),
                        None => return Err(TokenizeError::UnterminatedQuote('"')),
                    }
                }
            }
            '\\' => {
                in_token = true;
                match chars.next() {
                    Some('\n') => {}
                    Some(ch) => current.push(ch),
                    None => return Err(TokenizeError::TrailingEscape),
                }
            }
            '#' if !in_token => {
                for ch in chars.by_ref() {
                    if ch == '\n' {
                        break;
                    }
                }
            }
            _ => {
                in_token = true;
                current.push(c);
            }
        }
    }

    if in_token {
        tokens.push(current);
    }

    Ok(tokens)
}

/// Builtins implemented by the kernel shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    Cd,
    Echo,
    Exit,
    Export,
    Pwd,
    Set,
    Unset,
    True,
    False,
}

impl Builtin {
    /// Map a command name to a builtin.
    pub const fn from_name(name: &str) -> Option<Self> {
        // `match name` on `&str` is not const-friendly with all editions, so
        // compare the common names in a small table.
        const TABLE: [(&str, Builtin); 9] = [
            ("cd", Builtin::Cd),
            ("echo", Builtin::Echo),
            ("exit", Builtin::Exit),
            ("export", Builtin::Export),
            ("pwd", Builtin::Pwd),
            ("set", Builtin::Set),
            ("unset", Builtin::Unset),
            ("true", Builtin::True),
            ("false", Builtin::False),
        ];

        let mut index = 0;
        while index < TABLE.len() {
            let (candidate, builtin) = TABLE[index];
            if str_eq(name, candidate) {
                return Some(builtin);
            }
            index += 1;
        }
        None
    }

    /// Canonical name of the builtin.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cd => "cd",
            Self::Echo => "echo",
            Self::Exit => "exit",
            Self::Export => "export",
            Self::Pwd => "pwd",
            Self::Set => "set",
            Self::Unset => "unset",
            Self::True => "true",
            Self::False => "false",
        }
    }
}

const fn str_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// Detect a builtin from already-tokenized input.
pub fn detect_builtin(tokens: &[String]) -> Option<Builtin> {
    tokens.first().and_then(|name| Builtin::from_name(name))
}

/// A parsed command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// Command name or absolute path.
    pub program: String,
    /// Arguments after the program name.
    pub args: Vec<String>,
    /// Builtin resolved from `program`, if any.
    pub builtin: Option<Builtin>,
}

impl Command {
    /// Parse a command line, or return `Ok(None)` for an empty/comment line.
    pub fn parse(input: &str) -> Result<Option<Self>, TokenizeError> {
        let tokens = tokenize(input)?;
        let mut tokens = tokens.into_iter();
        let Some(program) = tokens.next() else {
            return Ok(None);
        };
        let builtin = Builtin::from_name(&program);
        Ok(Some(Self {
            program,
            args: tokens.collect(),
            builtin,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn splits_plain_words() {
        assert_eq!(
            tokenize("echo hola mundo").unwrap(),
            vec!["echo", "hola", "mundo"]
        );
        assert_eq!(tokenize("  a\tb\n c  ").unwrap(), vec!["a", "b", "c"]);
        assert!(tokenize("   ").unwrap().is_empty());
    }

    #[test]
    fn honours_quotes_and_escapes() {
        assert_eq!(
            tokenize(r#"echo "hola mundo""#).unwrap(),
            vec!["echo", "hola mundo"]
        );
        assert_eq!(tokenize("echo 'a  b'").unwrap(), vec!["echo", "a  b"]);
        assert_eq!(tokenize(r"a\ b").unwrap(), vec!["a b"]);
        assert_eq!(tokenize(r#""a\"b""#).unwrap(), vec!["a\"b"]);
        assert_eq!(tokenize(r#"a"b"c"#).unwrap(), vec!["abc"]);
    }

    #[test]
    fn keeps_empty_quoted_tokens() {
        assert_eq!(tokenize("'' \"\"").unwrap(), vec!["", ""]);
        assert_eq!(tokenize("a''b").unwrap(), vec!["ab"]);
    }

    #[test]
    fn strips_comments() {
        assert_eq!(tokenize("echo hi # trailing").unwrap(), vec!["echo", "hi"]);
        assert!(tokenize("# only a comment").unwrap().is_empty());
        assert_eq!(tokenize("a#b").unwrap(), vec!["a#b"]);
    }

    #[test]
    fn reports_lexical_errors() {
        assert_eq!(
            tokenize("echo 'unterminated"),
            Err(TokenizeError::UnterminatedQuote('\''))
        );
        assert_eq!(
            tokenize("echo \"unterminated"),
            Err(TokenizeError::UnterminatedQuote('"'))
        );
        assert_eq!(tokenize("echo \\"), Err(TokenizeError::TrailingEscape));
    }

    #[test]
    fn detects_builtins() {
        assert_eq!(Builtin::from_name("cd"), Some(Builtin::Cd));
        assert_eq!(Builtin::from_name("echo"), Some(Builtin::Echo));
        assert_eq!(Builtin::from_name("exit"), Some(Builtin::Exit));
        assert_eq!(Builtin::from_name("ls"), None);
        assert_eq!(Builtin::from_name("/bin/echo"), None);
        assert_eq!(Builtin::Cd.name(), "cd");

        let tokens = tokenize("echo hi").unwrap();
        assert_eq!(detect_builtin(&tokens), Some(Builtin::Echo));
        assert_eq!(detect_builtin(&[]), None);
    }

    #[test]
    fn parses_commands() {
        let command = Command::parse("echo hi there").unwrap().unwrap();
        assert_eq!(command.program, "echo");
        assert_eq!(command.args, vec!["hi", "there"]);
        assert_eq!(command.builtin, Some(Builtin::Echo));

        let command = Command::parse("/bin/ls -l").unwrap().unwrap();
        assert_eq!(command.program, "/bin/ls");
        assert_eq!(command.builtin, None);

        assert_eq!(Command::parse("   ").unwrap(), None);
        assert_eq!(Command::parse("# note").unwrap(), None);
    }

    #[test]
    fn const_str_eq() {
        assert!(str_eq("abc", "abc"));
        assert!(!str_eq("abc", "abd"));
        assert!(!str_eq("abc", "ab"));
    }
}
