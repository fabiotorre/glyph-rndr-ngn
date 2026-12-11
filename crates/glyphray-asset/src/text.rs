//! Line-level syntax shared by OBJ and MTL.

use std::borrow::Cow;
use std::path::Path;

use glyphray_core::{GlyphRndrNgnError, Result};

/// Read a text file, tolerating a BOM and non-UTF-8 bytes (older exporters write names and
/// comments in the system code page).
pub fn read_text(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|source| GlyphRndrNgnError::AssetIo {
        path: path.to_owned(),
        source,
    })?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

/// Call `handle(keyword, arguments)` for each statement, skipping blank lines and comments.
///
/// Messages returned by `handle` become errors that name `path` and the line.
pub fn for_each_statement(
    source: &str,
    path: &Path,
    mut handle: impl FnMut(&str, &str) -> std::result::Result<(), StatementError>,
) -> Result<()> {
    let mut lines = source.lines().zip(1..);
    while let Some((first, number)) = lines.next() {
        // Checked before joining: a comment may end in a backslash, e.g. a Windows directory.
        if first.trim_start().starts_with('#') {
            continue;
        }

        let mut line = Cow::Borrowed(first);
        while let Some(head) = line.strip_suffix('\\') {
            let next = lines.next().map_or("", |(next, _)| next);
            line = Cow::Owned(format!("{head} {next}"));
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (keyword, arguments) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        handle(keyword, arguments.trim()).map_err(|err| match err {
            StatementError::Syntax(message) => GlyphRndrNgnError::AssetParse {
                path: path.to_owned(),
                message: format!("line {number}: {message}"),
            },
            StatementError::Other(err) => err,
        })?;
    }
    Ok(())
}

pub enum StatementError {
    /// Problem with the statement itself; reported with its path and line.
    Syntax(String),
    /// Error that already carries its own context, such as one from a referenced file.
    Other(GlyphRndrNgnError),
}

impl From<String> for StatementError {
    fn from(message: String) -> Self {
        Self::Syntax(message)
    }
}

impl From<GlyphRndrNgnError> for StatementError {
    fn from(err: GlyphRndrNgnError) -> Self {
        Self::Other(err)
    }
}

/// Whitespace-separated values up to a trailing comment.
///
/// Not for names, which may contain spaces and `#`.
pub fn values(arguments: &str) -> impl Iterator<Item = &str> {
    arguments
        .split_whitespace()
        .take_while(|value| !value.starts_with('#'))
}

/// Parse up to `N` numbers. Those after the first `required` default to zero, extras are ignored.
pub fn parse_floats<const N: usize>(
    arguments: &str,
    required: usize,
) -> std::result::Result<[f32; N], String> {
    let mut floats = [0.0; N];
    let mut found = 0;
    for (slot, value) in floats.iter_mut().zip(values(arguments)) {
        *slot = value
            .parse()
            .ok()
            .filter(|float: &f32| float.is_finite())
            .ok_or_else(|| format!("invalid number `{value}`"))?;
        found += 1;
    }
    if found < required {
        return Err(format!("expected {required} numbers, found {found}"));
    }
    Ok(floats)
}
