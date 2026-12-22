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
    render(Parser::new_ext(body, OPTIONS))
}

/// One part of a body split at its `##` headings: the heading's text and
/// the HTML of everything up to the next `##`.
pub struct Section {
    pub title: String,
    pub html: String,
}

/// Render a Markdown body split at its `##` headings: the HTML before the
/// first one (empty if it starts with one), then one [`Section`] per `##`,
/// without the heading itself. Headings inside a section are shifted down a
/// level as in [`markdown_to_html`]. Fails if there are no `##` headings, or
/// one has no text.
pub fn markdown_to_sections(body: &str) -> Result<(String, Vec<Section>), String> {
    let mut intro = Vec::new();
    let mut sections: Vec<(String, Vec<Event<'_>>)> = Vec::new();
    let mut in_title = false;
    for event in Parser::new_ext(body, OPTIONS) {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2,
                ..
            }) => {
                in_title = true;
                sections.push((String::new(), Vec::new()));
            }
            Event::End(TagEnd::Heading(HeadingLevel::H2)) => in_title = false,
            // The title is plain text: formatting inside it is dropped.
            Event::Text(text) | Event::Code(text) if in_title => {
                if let Some((title, _)) = sections.last_mut() {
                    title.push_str(&text);
                }
            }
            _ if in_title => {}
            event => match sections.last_mut() {
                Some((_, events)) => events.push(event),
                None => intro.push(event),
            },
        }
    }
    if sections.is_empty() {
        return Err("`tabs = true` needs `##` headings to split the post at".into());
    }
    let sections = sections
        .into_iter()
        .map(|(title, events)| {
            let title = title.trim().to_owned();
            if title.is_empty() {
                return Err("a `##` heading has no text to use as its tab's name".to_owned());
            }
            Ok(Section {
                title,
                html: render(events),
            })
        })
        .collect::<Result<_, String>>()?;
    Ok((render(intro), sections))
}

const OPTIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS);

/// HTML for Markdown events, with headings shifted down a level.
fn render<'a>(events: impl IntoIterator<Item = Event<'a>>) -> String {
    let mut html = String::new();
    html::push_html(&mut html, events.into_iter().map(demote_heading));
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
