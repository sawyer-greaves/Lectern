//! Bounded, data-only BibTeX input and deterministic citation/reference formatting.
use crate::{
    model::{AssetSource, Content, Deck, LinkedAsset, MediaType},
    render::escape,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 4096;
const MAX_FIELD: usize = 16_384;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub key: String,
    pub kind: String,
    pub fields: BTreeMap<String, String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    Ieee,
    Apa,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bibliography {
    pub asset_id: String,
    pub style: Style,
    pub entries: Vec<Entry>,
    pub references_slide: Option<String>,
}
pub fn validate(entries: &[Entry]) -> Result<(), String> {
    if entries.len() > MAX_ENTRIES {
        return Err("Bibliography exceeds 4096 entries.".into());
    }
    let mut keys = BTreeSet::new();
    let mut total = 0;
    for e in entries {
        if !valid_key(&e.key) || !keys.insert(&e.key) {
            return Err(format!("Invalid or duplicate citation key: {}", e.key));
        }
        if e.kind.is_empty()
            || e.kind.len() > 64
            || !e
                .kind
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || e.fields.len() > 64
        {
            return Err("Invalid bibliography entry type or too many fields.".into());
        }
        for (k, v) in &e.fields {
            total += k.len() + v.len();
            if k.is_empty()
                || k.len() > 64
                || !k
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
                || v.len() > MAX_FIELD
                || v.contains('\0')
            {
                return Err(format!(
                    "Invalid or oversized bibliography field in {}.",
                    e.key
                ));
            }
        }
    }
    if total > 4 * 1024 * 1024 {
        return Err("Expanded bibliography exceeds 4 MiB.".into());
    }
    Ok(())
}
pub fn valid_key(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.chars()
            .all(|c| c.is_alphanumeric() || "-_.:/+".contains(c))
}
struct Parser<'a> {
    s: &'a str,
    i: usize,
    expanded: usize,
    strings: BTreeMap<String, String>,
}
impl Parser<'_> {
    fn fail(&self, what: &str) -> String {
        format!(
            "BibTeX line {}: {what}",
            self.s[..self.i].bytes().filter(|c| *c == b'\n').count() + 1
        )
    }
    fn peek(&self) -> Option<char> {
        self.s[self.i..].chars().next()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.i += c.len_utf8();
        Some(c)
    }
    fn space(&mut self) {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if self.peek() == Some('%') {
                while self.bump().is_some_and(|c| c != '\n') {}
            } else {
                break;
            }
        }
    }
    fn take(&mut self, c: char) -> bool {
        self.space();
        if self.peek() == Some(c) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn name(&mut self) -> Result<String, String> {
        self.space();
        let a = self.i;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
        {
            self.bump();
        }
        if self.i == a {
            Err(self.fail("Expected a name."))
        } else {
            Ok(self.s[a..self.i].to_string())
        }
    }
    fn group(&mut self, open: char) -> Result<String, String> {
        let close = if open == '{' {
            '}'
        } else if open == '(' {
            ')'
        } else {
            '"'
        };
        let a = self.i;
        let mut level = 0usize;
        while let Some(c) = self.bump() {
            if c == '\\' {
                self.bump();
                continue;
            }
            if c == '{' {
                level += 1;
                if level > 64 {
                    return Err(self.fail("Brace nesting exceeds 64 levels."));
                }
            } else if c == '}' && level > 0 {
                level -= 1;
            } else if c == close && level == 0 {
                return Ok(self.s[a..self.i - c.len_utf8()].into());
            }
        }
        Err(self.fail("Unclosed BibTeX value or entry."))
    }
    fn value(&mut self) -> Result<String, String> {
        let mut out = String::new();
        for _ in 0..256 {
            self.space();
            let part = match self.bump() {
                Some('{') => self.group('{')?,
                Some('"') => self.group('"')?,
                Some(c) if c.is_ascii_alphanumeric() => {
                    self.i -= c.len_utf8();
                    let word = self.name()?;
                    if word.bytes().all(|c| c.is_ascii_digit()) {
                        word
                    } else {
                        self.strings
                            .get(&word.to_lowercase())
                            .cloned()
                            .ok_or_else(|| {
                                self.fail(&format!(
                                    "Unknown string abbreviation {word}. Quote literal values."
                                ))
                            })?
                    }
                }
                _ => return Err(self.fail("Expected a braced, quoted or numeric field value.")),
            };
            if out.len() + part.len() > MAX_FIELD {
                return Err(self.fail("Expanded field exceeds 16 KiB."));
            }
            self.expanded += part.len();
            if self.expanded > 4 * 1024 * 1024 {
                return Err(self.fail("Expanded bibliography exceeds 4 MiB."));
            }
            out.push_str(&part);
            if !self.take('#') {
                return Ok(out);
            }
        }
        Err(self.fail("Too many concatenated values."))
    }
}
pub fn parse(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    if bytes.len() > MAX_BYTES {
        return Err("Choose a BibTeX file of at most 2 MiB.".into());
    }
    let s = std::str::from_utf8(bytes)
        .map_err(|_| "BibTeX must be UTF-8 text. Convert the file to UTF-8 and relink.")?
        .trim_start_matches('\u{feff}');
    if s.chars()
        .any(|c| c.is_control() && !['\n', '\r', '\t'].contains(&c))
    {
        return Err("BibTeX contains unsupported control characters.".into());
    }
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut p = Parser {
        s,
        i: 0,
        expanded: 0,
        strings: months
            .iter()
            .map(|m| (m[..3].to_lowercase(), m.to_string()))
            .collect(),
    };
    let mut entries = vec![];
    let mut keys = BTreeSet::new();
    loop {
        p.space();
        if p.i == s.len() {
            break;
        }
        if !p.take('@') {
            return Err(p.fail("Expected @type{key, ...}."));
        }
        let kind = p.name()?.to_lowercase();
        p.space();
        let open = p.bump().ok_or_else(|| p.fail("Expected an entry body."))?;
        if !['{', '('].contains(&open) {
            return Err(p.fail("Expected { or (."));
        }
        let close = if open == '{' { '}' } else { ')' };
        if kind == "comment" {
            p.group(open)?;
            continue;
        }
        if kind == "preamble" {
            p.value()?;
            p.take(',');
            if !p.take(close) {
                return Err(p.fail("Expected end of preamble."));
            }
            continue;
        }
        if kind == "string" {
            let key = p.name()?.to_lowercase();
            if !p.take('=') {
                return Err(p.fail("Expected = in string definition."));
            }
            let value = p.value()?;
            if p.strings.len() > 1024 {
                return Err(p.fail("Too many string abbreviations."));
            }
            if p.strings.insert(key.clone(), value).is_some() {
                return Err(p.fail(&format!("Duplicate string abbreviation {key}.")));
            }
            p.take(',');
            if !p.take(close) {
                return Err(p.fail("Expected end of string definition."));
            }
            continue;
        }
        p.space();
        let a = p.i;
        while p.peek().is_some_and(|c| c != ',' && c != close) {
            p.bump();
        }
        let key = s[a..p.i].trim().to_string();
        if !valid_key(&key) || !keys.insert(key.clone()) {
            return Err(p.fail(&format!("Invalid or duplicate citation key: {key}")));
        }
        let mut fields = BTreeMap::new();
        if p.take(',') {
            loop {
                if p.take(close) {
                    break;
                }
                let field = p.name()?.to_lowercase();
                if !p.take('=') {
                    return Err(p.fail("Expected = after field name."));
                }
                let value = p.value()?;
                if fields.insert(field.clone(), value).is_some() {
                    return Err(p.fail(&format!("Duplicate field {field} in {key}.")));
                }
                if fields.len() > 64 {
                    return Err(p.fail("At most 64 fields per entry."));
                }
                if p.take(close) {
                    break;
                }
                if !p.take(',') {
                    return Err(p.fail("Expected comma between fields."));
                }
            }
        } else if !p.take(close) {
            return Err(p.fail("Expected comma after citation key."));
        }
        entries.push(Entry { key, kind, fields });
        if entries.len() > MAX_ENTRIES {
            return Err(p.fail("Bibliography exceeds 4096 entries."));
        }
    }
    fn inherit(
        key: &str,
        all: &BTreeMap<String, Entry>,
        trail: &mut Vec<String>,
    ) -> Result<BTreeMap<String, String>, String> {
        if trail.len() > 8 || trail.iter().any(|k| k == key) {
            return Err(format!("Cyclic or too deeply nested crossref at {key}."));
        }
        let e = all
            .get(key)
            .ok_or_else(|| format!("Unknown crossref key: {key}"))?;
        let mut fields = e.fields.clone();
        if let Some(parent) = fields.get("crossref").cloned() {
            trail.push(key.into());
            let inherited = inherit(&parent, all, trail)?;
            trail.pop();
            for (k, v) in inherited {
                if k != "crossref" {
                    fields.entry(k).or_insert(v);
                }
            }
        }
        Ok(fields)
    }
    let all = entries
        .iter()
        .cloned()
        .map(|e| (e.key.clone(), e))
        .collect();
    let mut expanded = 0;
    for e in &mut entries {
        e.fields = inherit(&e.key, &all, &mut vec![])?;
        expanded += e
            .fields
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>();
        if expanded > 4 * 1024 * 1024 {
            return Err("Expanded crossrefs exceed 4 MiB.".into());
        }
    }
    validate(&entries)?;
    Ok(entries)
}
pub fn load(path: &Path) -> Result<Vec<Entry>, String> {
    parse(&crate::export::read_regular(path, MAX_BYTES)?)
}
pub fn asset_for_path(path: &Path, directory: Option<&Path>) -> Result<LinkedAsset, String> {
    if !path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("bib") || s.eq_ignore_ascii_case("bibtex"))
    {
        return Err("Choose a local .bib or .bibtex file.".into());
    }
    let path = path
        .canonicalize()
        .map_err(|e| format!("Cannot open bibliography: {e}"))?;
    let source = directory
        .and_then(|d| path.strip_prefix(d).ok())
        .and_then(Path::to_str)
        .filter(|p| crate::model::safe_project_path(p))
        .map(|p| AssetSource::Project { path: p.into() })
        .unwrap_or_else(|| AssetSource::External {
            path: path.to_string_lossy().into_owned(),
        });
    Ok(LinkedAsset {
        id: crate::model::new_id(),
        media_type: MediaType::Bibtex,
        source,
    })
}
/// Text conversion is data-only. Braces protect names/case; TeX is never evaluated.
pub fn plain(s: &str) -> String {
    let mut s = s
        .replace("\\&", "&")
        .replace("\\%", "%")
        .replace("\\_", "_")
        .replace("\\#", "#")
        .replace("\\textbackslash", "\\")
        .replace('~', " ")
        .replace("--", "–");
    for (command, ch) in [
        ("\\'e", "é"),
        ("\\'a", "á"),
        ("\\'i", "í"),
        ("\\'o", "ó"),
        ("\\'u", "ú"),
        ("\\\"u", "ü"),
        ("\\\"o", "ö"),
        ("\\\"a", "ä"),
        ("\\`e", "è"),
        ("\\ss", "ß"),
        ("\\o", "ø"),
        ("\\ae", "æ"),
    ] {
        s = s.replace(command, ch);
    }
    for command in ["\\emph", "\\textit", "\\textbf", "\\textrm", "\\url"] {
        s = s.replace(command, "");
    }
    s = s.replace(['{', '}'], "");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn split_names(s: &str) -> Vec<String> {
    let mut names = vec![];
    let mut level = 0;
    let mut from = 0;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let c = rest.chars().next().unwrap();
        if c == '{' {
            level += 1;
        }
        if c == '}' {
            level = (level - 1).max(0);
        }
        if level == 0 && rest.starts_with(" and ") {
            names.push(s[from..i].trim().into());
            i += 5;
            from = i;
        } else {
            i += c.len_utf8();
        }
    }
    if !s[from..].trim().is_empty() {
        names.push(s[from..].trim().into());
    }
    names
}
#[derive(Clone)]
struct Person {
    family: String,
    given: String,
    corporate: bool,
    suffix: String,
}
fn person(s: &str) -> Person {
    if s.starts_with('{') && s.ends_with('}') {
        return Person {
            family: plain(s),
            given: String::new(),
            corporate: true,
            suffix: String::new(),
        };
    }
    let parts = s.split(',').map(str::trim).collect::<Vec<_>>();
    let (family, given, suffix) = if parts.len() > 1 {
        (
            plain(parts[0]),
            plain(parts[parts.len() - 1]),
            if parts.len() > 2 {
                plain(parts[1])
            } else {
                String::new()
            },
        )
    } else {
        let words = s.split_whitespace().collect::<Vec<_>>();
        let mut first = words.len().saturating_sub(1);
        while first > 0
            && words[first - 1]
                .chars()
                .next()
                .is_some_and(char::is_lowercase)
        {
            first -= 1;
        }
        (
            plain(&words[first..].join(" ")),
            plain(&words[..first].join(" ")),
            String::new(),
        )
    };
    Person {
        family,
        given,
        corporate: false,
        suffix,
    }
}
fn people(e: &Entry) -> Vec<Person> {
    split_names(
        e.fields
            .get("author")
            .or_else(|| e.fields.get("editor"))
            .map(String::as_str)
            .unwrap_or(""),
    )
    .iter()
    .map(|s| person(s))
    .collect()
}
fn initials(s: &str) -> String {
    s.split_whitespace()
        .filter_map(|word| {
            let parts = word
                .split('-')
                .filter_map(|p| {
                    p.chars()
                        .find(|c| c.is_alphabetic())
                        .map(|c| format!("{}.", c.to_uppercase()))
                })
                .collect::<Vec<_>>();
            (!parts.is_empty()).then(|| parts.join("-"))
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn field(e: &Entry, name: &str) -> String {
    plain(e.fields.get(name).map(String::as_str).unwrap_or(""))
}
fn year(e: &Entry) -> String {
    let y = field(e, "year");
    if !y.is_empty() {
        y
    } else {
        let d = field(e, "date");
        if d.len() >= 4 && d.is_char_boundary(4) {
            d[..4].into()
        } else {
            "n.d.".into()
        }
    }
}
fn title(e: &Entry) -> String {
    let t = field(e, "title");
    if t.is_empty() { e.key.clone() } else { t }
}
fn author_label(e: &Entry) -> String {
    let p = people(e);
    match p.len() {
        0 => title(e),
        1 => p[0].family.clone(),
        2 => format!("{} & {}", p[0].family, p[1].family),
        _ => format!("{} et al.", p[0].family),
    }
}
fn authors(e: &Entry, style: Style) -> String {
    let p = people(e);
    if p.is_empty() {
        return String::new();
    }
    let render = |p: &Person| {
        if p.corporate {
            return p.family.clone();
        }
        let initial = initials(&p.given);
        let name = if style == Style::Apa {
            if initial.is_empty() {
                p.family.clone()
            } else {
                format!("{}, {initial}", p.family)
            }
        } else {
            format!("{initial} {}", p.family).trim().into()
        };
        if p.suffix.is_empty() {
            name
        } else {
            format!("{name}, {}", p.suffix)
        }
    };
    let mut names = p.iter().map(render).collect::<Vec<_>>();
    if style == Style::Ieee && names.len() > 6 {
        return format!("{} et al.", names[0]);
    }
    if style == Style::Apa && names.len() > 20 {
        let last = names.pop().unwrap();
        names.truncate(19);
        return format!("{}, … {last}", names.join(", "));
    }
    if names.len() == 1 {
        return names[0].clone();
    }
    let last = names.pop().unwrap();
    let separator = if style == Style::Apa { "&" } else { "and" };
    format!(
        "{}{comma} {separator} {last}",
        names.join(", "),
        comma = if style == Style::Apa || names.len() > 1 {
            ","
        } else {
            ""
        }
    )
}
fn doi_url(e: &Entry) -> String {
    let d = field(e, "doi");
    if !d.is_empty() {
        format!(
            "https://doi.org/{}",
            d.trim_start_matches("https://doi.org/")
                .trim_start_matches("http://dx.doi.org/")
                .trim_start_matches("doi:")
        )
    } else {
        field(e, "url")
    }
}
fn italic(s: &str) -> String {
    format!("<em>{}</em>", escape(s))
}
fn sentence(s: &str) -> String {
    if s.ends_with(['.', '?', '!']) {
        s.into()
    } else {
        format!("{s}.")
    }
}
/// Standard common-entry APA7 / IEEE layouts; unknown types use an explicit generic layout.
pub fn reference(e: &Entry, style: Style, year_suffix: &str) -> String {
    let a = escape(&authors(e, style));
    let t = title(e);
    let y = format!("{}{year_suffix}", year(e));
    let venue = field(e, "journal");
    let book = field(e, "booktitle");
    let publisher = field(e, "publisher");
    let volume = field(e, "volume");
    let number = field(e, "number");
    let pages = field(e, "pages");
    let edition = field(e, "edition");
    let mut out = String::new();
    if style == Style::Apa {
        if !a.is_empty() {
            out.push_str(&sentence(&a));
            out.push(' ');
        } else {
            out.push_str(&sentence(&italic(&t)));
            out.push(' ');
        }
        out.push_str(&format!("({}). ", escape(&y)));
        let article = matches!(
            e.kind.as_str(),
            "article" | "inproceedings" | "conference" | "incollection" | "inbook"
        );
        if !a.is_empty() {
            let mut title = if article { escape(&t) } else { italic(&t) };
            if !article && !edition.is_empty() {
                title.push_str(&format!(" ({} ed.)", escape(&edition)));
            }
            out.push_str(&sentence(&title));
            out.push(' ');
        }
        if !venue.is_empty() {
            out.push_str(&italic(&venue));
            if !volume.is_empty() {
                out.push_str(&format!(", {}", italic(&volume)));
            }
            if !number.is_empty() {
                out.push_str(&format!("({})", escape(&number)));
            }
            if !pages.is_empty() {
                out.push_str(&format!(", {}", escape(&pages)));
            }
            out.push_str(". ");
        } else if !book.is_empty() {
            out.push_str(&format!("In {}", italic(&book)));
            if !pages.is_empty() {
                out.push_str(&format!(" (pp. {})", escape(&pages)));
            }
            out.push_str(". ");
        }
        if matches!(e.kind.as_str(), "phdthesis" | "mastersthesis") {
            out.push_str(&format!(
                "[{}, {}]. ",
                if e.kind == "phdthesis" {
                    "Doctoral dissertation"
                } else {
                    "Master’s thesis"
                },
                escape(&field(e, "school"))
            ));
        }
        if !publisher.is_empty() {
            out.push_str(&format!("{}. ", escape(&publisher)));
        }
        let url = doi_url(e);
        if !url.is_empty() {
            out.push_str(&escape(&url));
        }
    } else {
        if !a.is_empty() {
            out.push_str(&a);
            out.push_str(", ");
        }
        if matches!(e.kind.as_str(), "book" | "manual" | "proceedings") {
            out.push_str(&italic(&t));
            out.push_str(", ");
            if !edition.is_empty() {
                out.push_str(&format!("{} ed., ", escape(&edition)));
            }
            let address = field(e, "address");
            if !address.is_empty() {
                out.push_str(&escape(&address));
                out.push_str(": ");
            }
            if !publisher.is_empty() {
                out.push_str(&escape(&publisher));
                out.push_str(", ");
            }
        } else {
            out.push_str(&format!("“{},” ", escape(t.trim_end_matches('.'))));
            if !venue.is_empty() {
                out.push_str(&italic(&venue));
                out.push_str(", ");
            } else if !book.is_empty() {
                out.push_str(&format!("in {}, ", italic(&book)));
            } else if matches!(e.kind.as_str(), "phdthesis" | "mastersthesis") {
                out.push_str(if e.kind == "phdthesis" {
                    "Ph.D. dissertation, "
                } else {
                    "M.S. thesis, "
                });
                out.push_str(&escape(&field(e, "school")));
                out.push_str(", ");
            }
        }
        if !volume.is_empty() {
            out.push_str(&format!("vol. {}, ", escape(&volume)));
        }
        if !number.is_empty() {
            out.push_str(&format!("no. {}, ", escape(&number)));
        }
        if !pages.is_empty() {
            out.push_str(&format!("pp. {}, ", escape(&pages)));
        }
        out.push_str(&format!("{}.", escape(&y)));
        let doi = field(e, "doi");
        let url = field(e, "url");
        if !doi.is_empty() {
            out.push_str(&format!(
                " doi: {}.",
                escape(doi.trim_start_matches("https://doi.org/"))
            ));
        } else if !url.is_empty() {
            out.push_str(&format!(" [Online]. Available: {}", escape(&url)));
        }
    }
    out.trim().into()
}
/// Append outside a completed block without damaging its closing delimiter.
pub fn append_source(source: &str, key: &str) -> Result<String, String> {
    if !valid_key(key) {
        return Err("Choose a valid citation key.".into());
    }
    let mut fence = None;
    for line in source.split('\n') {
        if let Some(marker) = fence {
            if line.trim() == marker {
                fence = None;
            }
        } else {
            fence = crate::rich_text::fence(line);
        }
    }
    if fence.is_some() {
        return Err("Close the unfinished code or display-math block before inserting a citation, or select another text object.".into());
    }
    let last = source.rsplit('\n').next().unwrap_or("").trim();
    let separator = if last == "```" || last == "$$" {
        "\n"
    } else if source.is_empty() || source.ends_with(char::is_whitespace) {
        ""
    } else {
        " "
    };
    Ok(format!("{source}{separator}\\cite{{{key}}}"))
}

/// Match one complete, bounded citation at the start of prose.
pub fn token(s: &str) -> Option<(usize, Vec<String>)> {
    let rest = s.strip_prefix("\\cite{")?;
    let end = rest.find('}')?;
    if end > 8192 || rest[..end].contains(['{', '\n']) {
        return None;
    }
    let keys = rest[..end]
        .split(',')
        .map(str::trim)
        .map(str::to_string)
        .collect::<Vec<_>>();
    if keys.is_empty() || keys.len() > 32 || keys.iter().any(|k| !valid_key(k)) {
        return None;
    }
    Some((6 + end + 1, keys))
}
/// Scan only prose tokens, following the renderer's code/math exclusions.
pub fn groups(source: &str) -> Vec<Vec<String>> {
    let (_, prose) = crate::rich_text::math_and_prose(source);
    let mut out = vec![];
    let mut rest = prose.as_str();
    while !rest.is_empty() {
        if rest.starts_with("\\$") || rest.starts_with("\\\\") {
            rest = &rest[2..];
            continue;
        }
        if rest.starts_with("$$") {
            rest = &rest[2..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('`') {
            if let Some(n) = after.find('`').filter(|n| *n > 0) {
                rest = &after[n + 1..];
                continue;
            }
        }
        if let Some(after) = rest.strip_prefix('$') {
            if let Some(n) = crate::render::math_end(after) {
                rest = &after[n + 1..];
                continue;
            }
        }
        if let Some((n, keys)) = token(rest) {
            out.push(keys);
            rest = &rest[n..];
        } else {
            let c = rest.chars().next().unwrap();
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}
pub fn keys(source: &str) -> Vec<String> {
    groups(source).into_iter().flatten().collect()
}
pub fn labels_for(deck: &Deck, context: &Context) -> BTreeMap<String, String> {
    let mut labels = context
        .cited
        .iter()
        .map(|key| (key.clone(), context.label(std::slice::from_ref(key))))
        .collect::<BTreeMap<_, _>>();
    for element in deck.slides.iter().flat_map(|s| &s.elements) {
        if let Content::Text { text, .. } = &element.content {
            for group in groups(text) {
                labels.insert(group.join(","), context.label(&group));
            }
        }
    }
    labels
}
#[derive(Clone)]
pub struct Context {
    pub style: Style,
    pub entries: Vec<Entry>,
    pub cited: Vec<String>,
    pub missing: Vec<String>,
    suffixes: BTreeMap<String, String>,
}
impl Context {
    pub fn new(deck: &Deck, entries: Option<&[Entry]>) -> Self {
        let style = deck
            .bibliography
            .as_ref()
            .map(|b| b.style)
            .unwrap_or_default();
        let entries = entries
            .map(<[Entry]>::to_vec)
            .or_else(|| deck.bibliography.as_ref().map(|b| b.entries.clone()))
            .unwrap_or_default();
        let mut cited = vec![];
        let mut seen = BTreeSet::new();
        for element in deck.slides.iter().flat_map(|s| &s.elements) {
            if let Content::Text { text, .. } = &element.content {
                for key in keys(text) {
                    if seen.insert(key.clone()) {
                        cited.push(key);
                    }
                }
            }
        }
        let missing = cited
            .iter()
            .filter(|k| !entries.iter().any(|e| e.key == **k))
            .cloned()
            .collect();
        let mut suffixes = BTreeMap::new();
        if style == Style::Apa {
            let mut groups: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
            for e in entries.iter().filter(|e| seen.contains(&e.key)) {
                groups
                    .entry(format!("{}|{}", author_label(e), year(e)))
                    .or_default()
                    .push(e);
            }
            for group in groups.values_mut() {
                if group.len() > 1 {
                    group.sort_by_key(|e| (title(e), e.key.clone()));
                    for (i, e) in group.iter().enumerate() {
                        let suffix = if i < 26 {
                            ((b'a' + i as u8) as char).to_string()
                        } else {
                            format!("-{}", i + 1)
                        };
                        suffixes.insert(e.key.clone(), suffix);
                    }
                }
            }
        }
        Self {
            style,
            entries,
            cited,
            missing,
            suffixes,
        }
    }
    pub fn label(&self, keys: &[String]) -> String {
        let mut ordered = keys.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|key| {
            if self.style == Style::Apa {
                self.entries
                    .iter()
                    .find(|e| e.key == **key)
                    .map(|e| {
                        format!(
                            "{}|{}|{}",
                            authors(e, Style::Apa).to_lowercase(),
                            year(e),
                            title(e)
                        )
                    })
                    .unwrap_or_else(|| format!("~{key}"))
            } else {
                format!(
                    "{:08}",
                    self.cited
                        .iter()
                        .position(|k| k == *key)
                        .unwrap_or(usize::MAX)
                )
            }
        });
        ordered.dedup();
        let labels = ordered
            .into_iter()
            .map(|key| {
                let entry = self.entries.iter().find(|e| &e.key == key);
                match (entry, self.style) {
                    (None, _) => format!("?{key}"),
                    (Some(_), Style::Ieee) => self
                        .cited
                        .iter()
                        .position(|k| k == key)
                        .map(|n| (n + 1).to_string())
                        .unwrap_or_else(|| "?".into()),
                    (Some(e), Style::Apa) => format!(
                        "{}, {}{}",
                        author_label(e),
                        year(e),
                        self.suffixes.get(key).map(String::as_str).unwrap_or("")
                    ),
                }
            })
            .collect::<Vec<_>>();
        if self.style == Style::Ieee {
            labels
                .iter()
                .map(|s| format!("[{s}]"))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            format!("({})", labels.join("; "))
        }
    }
    pub fn references(&self) -> Vec<(String, String)> {
        let mut entries = self
            .cited
            .iter()
            .filter_map(|key| self.entries.iter().find(|e| &e.key == key))
            .collect::<Vec<_>>();
        if self.style == Style::Apa {
            entries.sort_by_key(|e| {
                (
                    authors(e, Style::Apa).to_lowercase(),
                    year(e),
                    title(e),
                    e.key.clone(),
                )
            });
        }
        entries
            .into_iter()
            .map(|e| {
                (
                    if self.style == Style::Ieee {
                        self.label(std::slice::from_ref(&e.key))
                    } else {
                        String::new()
                    },
                    reference(
                        e,
                        self.style,
                        self.suffixes.get(&e.key).map(String::as_str).unwrap_or(""),
                    ),
                )
            })
            .collect()
    }
    pub fn strict(&self) -> Result<(), String> {
        if !self.missing.is_empty() {
            return Err(format!(
                "Unknown citation key(s): {}. Open Citations and relink or correct \\cite{{...}}.",
                self.missing.join(", ")
            ));
        }
        Ok(())
    }
}
pub fn resolved<'a>(deck: &'a Deck, views: &'a crate::figures::Views) -> Option<&'a [Entry]> {
    deck.bibliography
        .as_ref()
        .and_then(|b| views.get(&b.asset_id))
        .and_then(|v| v.bibliography.as_deref())
}
pub fn sync_snapshot(deck: &mut Deck, views: &crate::figures::Views) {
    let entries = resolved(deck, views).map(<[Entry]>::to_vec);
    if let (Some(b), Some(entries)) = (&mut deck.bibliography, entries) {
        b.entries = entries;
    }
}
