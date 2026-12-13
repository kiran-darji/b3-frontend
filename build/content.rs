//! What posts and jobs share: finding the files, splitting off and parsing
//! the TOML header, rendering the Markdown body, and the naming rule.

use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde::de::DeserializeOwned;

/// Parse every `.md` file in `dir` (in file-name order) with `parse`,
/// failing the build with the file's path if one is malformed. A missing
/// directory means no entries. Also tells Cargo to rerun when `dir` changes.
pub fn load<T>(dir: &str, parse: impl Fn(&Path) -> Result<T, String>) -> Vec<T> {
    println!("cargo::rerun-if-changed={dir}");
    if !Path::new(dir).exists() {
        return Vec::new();
    }
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("read {dir}: {err}"))
        .map(|entry| {
            entry
                .unwrap_or_else(|err| panic!("read {dir}: {err}"))
                .path()
        })
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| parse(path).unwrap_or_else(|err| panic!("{}: {err}", path.display())))
        .collect()
}

/// A file's TOML header, parsed into `T`, and its Markdown body.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<(T, String), String> {
    let source = fs::read_to_string(path).map_err(|err| err.to_string())?;
    let source = source.replace("\r\n", "\n");
    let rest = source
        .strip_prefix("+++\n")
        .ok_or("must start with a `+++` line, then the TOML header")?;
    let (header, body) = rest
        .split_once("\n+++\n")
        .ok_or("the TOML header must end with a `+++` line")?;
    let meta = toml::from_str(header).map_err(|err| format!("bad header: {err}"))?;
    Ok((meta, body.to_owned()))
}

/// The file name without `.md`.
pub fn file_stem(path: &Path) -> Result<&str, String> {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| "file name is not valid UTF-8".to_owned())
}

/// Lowercase letters, digits and hyphens, and not empty: the rule for
/// slugs and tags. `what` names it in the error, e.g. "slug".
pub fn check_name(what: &str, name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{what} `{name}` must be lowercase letters, digits and hyphens"
        ))
    }
}

/// Render a Markdown body to HTML. Headings are shifted one level down
/// (`##` becomes `<h3>`): each entry's own title is an `<h2>` on its page,
/// so its sections must start at `<h3>` to sit under it in the outline.
pub fn markdown_to_html(body: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;
    let mut html = String::new();
    html::push_html(
        &mut html,
        Parser::new_ext(body, options).map(demote_heading),
    );
    html
}

/// Shift a heading one level down; `######` stays at `<h6>`.
fn demote_heading(event: Event<'_>) -> Event<'_> {
    fn lower(level: HeadingLevel) -> HeadingLevel {
        match level {
            HeadingLevel::H1 => HeadingLevel::H2,
            HeadingLevel::H2 => HeadingLevel::H3,
            HeadingLevel::H3 => HeadingLevel::H4,
            HeadingLevel::H4 => HeadingLevel::H5,
            HeadingLevel::H5 | HeadingLevel::H6 => HeadingLevel::H6,
        }
    }
    match event {
        Event::Start(Tag::Heading {
            level,
            id,
            classes,
            attrs,
        }) => Event::Start(Tag::Heading {
            level: lower(level),
            id,
            classes,
            attrs,
        }),
        Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(lower(level))),
        other => other,
    }
}
