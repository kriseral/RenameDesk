use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameParts<'a> {
    pub stem: &'a str,
    pub extension: Option<&'a str>,
}

/// Split a single filename at its final ASCII dot while preserving spelling.
/// A lone leading dot marks a dotfile rather than an extension separator.
pub fn split_filename(name: &str) -> NameParts<'_> {
    let Some(dot) = name.rfind('.') else {
        return NameParts {
            stem: name,
            extension: None,
        };
    };

    if dot == 0 && name[1..].find('.').is_none() {
        return NameParts {
            stem: name,
            extension: None,
        };
    }

    NameParts {
        stem: &name[..dot],
        extension: Some(&name[dot + 1..]),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilenameError {
    Empty,
    DotSegment,
    NotSingleComponent,
    ControlCharacter,
    ForbiddenCharacter(char),
    TrailingSpaceOrDot,
    ReservedDeviceName,
}

impl fmt::Display for FilenameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("filename is empty"),
            Self::DotSegment => formatter.write_str("'.' and '..' are not filenames"),
            Self::NotSingleComponent => formatter.write_str("filename must be a single component"),
            Self::ControlCharacter => formatter.write_str("control characters are not allowed"),
            Self::ForbiddenCharacter(character) => {
                write!(
                    formatter,
                    "character {character:?} is not allowed in a Windows filename"
                )
            }
            Self::TrailingSpaceOrDot => {
                formatter.write_str("a Windows filename cannot end in an ASCII space or dot")
            }
            Self::ReservedDeviceName => {
                formatter.write_str("filename uses a reserved Windows device name")
            }
        }
    }
}

impl std::error::Error for FilenameError {}

/// Validate one ordinary Windows filename component without sanitizing it.
pub fn validate_windows_filename(name: &str) -> Result<(), FilenameError> {
    if name.is_empty() {
        return Err(FilenameError::Empty);
    }
    if name == "." || name == ".." {
        return Err(FilenameError::DotSegment);
    }
    if name.contains(['/', '\\']) {
        return Err(FilenameError::NotSingleComponent);
    }

    for character in name.chars() {
        if character.is_control() {
            return Err(FilenameError::ControlCharacter);
        }
        if matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
            return Err(FilenameError::ForbiddenCharacter(character));
        }
    }

    if name.ends_with([' ', '.']) {
        return Err(FilenameError::TrailingSpaceOrDot);
    }

    if has_reserved_device_name(name) {
        return Err(FilenameError::ReservedDeviceName);
    }

    Ok(())
}

fn has_reserved_device_name(name: &str) -> bool {
    let base = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches([' ', '.']);

    if ["CON", "PRN", "AUX", "NUL"].contains(&base.to_ascii_uppercase().as_str()) {
        return true;
    }

    ["COM", "LPT"].iter().any(|prefix| {
        let Some(suffix) = base.get(prefix.len()..) else {
            return false;
        };

        base.get(..prefix.len())
            .is_some_and(|base_prefix| base_prefix.eq_ignore_ascii_case(prefix))
            && suffix.chars().count() == 1
            && suffix
                .chars()
                .next()
                .is_some_and(|digit| matches!(digit, '1'..='9' | '¹' | '²' | '³'))
    })
}

#[cfg(test)]
mod tests {
    use super::{split_filename, validate_windows_filename, FilenameError, NameParts};

    #[test]
    fn splits_common_windows_filename_shapes() {
        assert_eq!(
            split_filename("archive.tar.gz"),
            NameParts {
                stem: "archive.tar",
                extension: Some("gz")
            }
        );
        assert_eq!(
            split_filename("PHOTO.JPG"),
            NameParts {
                stem: "PHOTO",
                extension: Some("JPG")
            }
        );
        assert_eq!(
            split_filename(".env.local"),
            NameParts {
                stem: ".env",
                extension: Some("local")
            }
        );
    }

    #[test]
    fn treats_lone_leading_dot_as_a_dotfile() {
        assert_eq!(
            split_filename(".gitignore"),
            NameParts {
                stem: ".gitignore",
                extension: None
            }
        );
    }

    #[test]
    fn retains_empty_extension_for_trailing_dot_validation() {
        assert_eq!(
            split_filename("report."),
            NameParts {
                stem: "report",
                extension: Some("")
            }
        );
        assert_eq!(
            validate_windows_filename("report."),
            Err(FilenameError::TrailingSpaceOrDot)
        );
    }

    #[test]
    fn accepts_ordinary_single_component_names_without_normalizing_unicode() {
        for name in ["COM10.txt", "a.b.c", "é.txt", "e\u{301}.txt", ".gitignore"] {
            assert_eq!(validate_windows_filename(name), Ok(()), "{name:?}");
        }
    }

    #[test]
    fn rejects_empty_segments_and_paths() {
        for (name, expected) in [
            ("", FilenameError::Empty),
            (".", FilenameError::DotSegment),
            ("..", FilenameError::DotSegment),
            ("..\\x", FilenameError::NotSingleComponent),
            ("a/b", FilenameError::NotSingleComponent),
            ("a:b", FilenameError::ForbiddenCharacter(':')),
        ] {
            assert_eq!(validate_windows_filename(name), Err(expected), "{name:?}");
        }
    }

    #[test]
    fn rejects_windows_forbidden_characters_and_controls() {
        for character in ['<', '>', ':', '"', '|', '?', '*'] {
            let name = format!("a{character}b");
            assert_eq!(
                validate_windows_filename(&name),
                Err(FilenameError::ForbiddenCharacter(character)),
                "{name:?}"
            );
        }
        assert_eq!(
            validate_windows_filename("line\nfeed"),
            Err(FilenameError::ControlCharacter)
        );
    }

    #[test]
    fn rejects_trailing_spaces_and_dots_without_sanitizing() {
        assert_eq!(
            validate_windows_filename("report "),
            Err(FilenameError::TrailingSpaceOrDot)
        );
        assert_eq!(
            validate_windows_filename("report."),
            Err(FilenameError::TrailingSpaceOrDot)
        );
    }

    #[test]
    fn rejects_reserved_device_names_even_with_extensions() {
        for name in [
            "NUL.txt",
            "com1.JPG",
            "LPT¹.txt",
            "PRN.data.backup",
            "AUX",
            "CON .txt",
        ] {
            assert_eq!(
                validate_windows_filename(name),
                Err(FilenameError::ReservedDeviceName),
                "{name:?}"
            );
        }
    }
}
