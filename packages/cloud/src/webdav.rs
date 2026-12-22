//! The parts of WebDAV that Nextcloud and OxiCloud share: addresses, request bodies and answers.

use std::fmt::Write;
use std::time::SystemTime;

use inkspace_core::{DocumentPath, Entry};
use jiff::fmt::rfc2822;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use roxmltree::{Document, Node};

const DAV: &str = "DAV:";
const OWNCLOUD: &str = "http://owncloud.org/ns";
const NEXTCLOUD: &str = "http://nextcloud.org/ns";

/// Everything but the characters that never need escaping in a path.
const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

const PROPERTIES: &str = "<d:resourcetype/><d:getetag/><d:getlastmodified/><d:getcontentlength/>\
    <oc:permissions/><nc:mount-type/><nc:lock-owner-displayname/>";

pub const LOCK_BODY: &str = "<?xml version=\"1.0\"?><d:lockinfo xmlns:d=\"DAV:\">\
    <d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype>\
    <d:owner>Inkspace</d:owner></d:lockinfo>";

/// A file or folder as a server describes it.
#[derive(Debug, Eq, PartialEq)]
pub struct Resource {
    pub entry: Entry,
    pub lock_owner: Option<String>,
}

pub fn encode(segment: &str) -> String {
    utf8_percent_encode(segment, SEGMENT).to_string()
}

/// `path` with every name escaped.
pub fn encode_path(path: &DocumentPath) -> String {
    let names: Vec<_> = path.as_str().split('/').map(encode).collect();
    names.join("/")
}

pub fn propfind_body() -> String {
    format!(
        "<?xml version=\"1.0\"?><d:propfind xmlns:d=\"{DAV}\" xmlns:oc=\"{OWNCLOUD}\" \
         xmlns:nc=\"{NEXTCLOUD}\"><d:prop>{PROPERTIES}</d:prop></d:propfind>"
    )
}

/// A search below `scope` for what `condition` describes, newest first.
pub fn search_body(scope: &str, condition: &str, limit: usize) -> String {
    format!(
        "<?xml version=\"1.0\"?><d:searchrequest xmlns:d=\"{DAV}\" xmlns:oc=\"{OWNCLOUD}\" \
         xmlns:nc=\"{NEXTCLOUD}\"><d:basicsearch>\
         <d:select><d:prop>{PROPERTIES}</d:prop></d:select>\
         <d:from><d:scope><d:href>{}</d:href><d:depth>infinity</d:depth></d:scope></d:from>\
         <d:where>{condition}</d:where>\
         <d:orderby><d:order><d:prop><d:getlastmodified/></d:prop><d:descending/></d:order>\
         </d:orderby><d:limit><d:nresults>{limit}</d:nresults></d:limit>\
         </d:basicsearch></d:searchrequest>",
        escape(scope)
    )
}

pub fn escape(text: &str) -> String {
    text.chars().fold(String::new(), |mut escaped, character| {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            // Not allowed in XML at all.
            character if character.is_control() => {}
            character => {
                let _ = escaped.write_char(character);
            }
        }
        escaped
    })
}

/// Reads a `207 Multi-Status` answer. `root` is the part of every address before the path, not
/// escaped and with a trailing `/`. Leaves out what Inkspace cannot name. `None` when it is not
/// such an answer.
pub fn parse_multistatus(text: &str, root: &str) -> Option<Vec<Resource>> {
    let document = Document::parse(text).ok()?;
    let multistatus = document.root_element();
    if !multistatus.has_tag_name((DAV, "multistatus")) {
        return None;
    }
    let responses = multistatus
        .children()
        .filter(|node| node.has_tag_name((DAV, "response")));
    Some(
        responses
            .filter_map(|response| parse_response(response, root))
            .collect(),
    )
}

fn parse_response(response: Node<'_, '_>, root: &str) -> Option<Resource> {
    let href = child_text(response, DAV, "href")?;
    let href = percent_decode_str(href).decode_utf8().ok()?;
    // Some servers answer with the full address, and proxies may add a prefix.
    let (_, path) = href.split_once(root)?;
    let path = DocumentPath::parse(path.trim_end_matches('/')).ok()?;

    // Properties a server lacks come in a group of their own with another status.
    let found = response
        .children()
        .filter(|node| node.has_tag_name((DAV, "propstat")))
        .find(|group| {
            child_text(*group, DAV, "status").is_some_and(|status| status.contains(" 200"))
        })?;
    let properties = found
        .children()
        .find(|node| node.has_tag_name((DAV, "prop")))?;
    let is_folder = properties
        .descendants()
        .any(|node| node.has_tag_name((DAV, "collection")));
    let permissions = child_text(properties, OWNCLOUD, "permissions");
    // A folder never has the letter for changing a file, but one for creating files in it.
    let write_permission = if is_folder { 'C' } else { 'W' };
    Some(Resource {
        entry: Entry {
            path,
            is_folder,
            size: child_text(properties, DAV, "getcontentlength")
                .and_then(|size| size.parse().ok())
                .unwrap_or_default(),
            modified: child_text(properties, DAV, "getlastmodified").and_then(parse_date),
            revision: child_text(properties, DAV, "getetag")
                .unwrap_or_default()
                .to_owned(),
            can_write: permissions.is_none_or(|letters| letters.contains(write_permission)),
            is_external: child_text(properties, NEXTCLOUD, "mount-type")
                .is_some_and(|kind| kind.starts_with("external")),
        },
        lock_owner: child_text(properties, NEXTCLOUD, "lock-owner-displayname").map(str::to_owned),
    })
}

fn child_text<'a>(node: Node<'a, '_>, namespace: &str, name: &str) -> Option<&'a str> {
    node.children()
        .find(|child| child.has_tag_name((namespace, name)))?
        .text()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn parse_date(text: &str) -> Option<SystemTime> {
    // The HTTP form names the zone, RFC 2822 wants its offset.
    let text = text.replace("GMT", "+0000");
    let date = rfc2822::parse(&text).ok()?;
    Some(date.timestamp().into())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    const ROOT: &str = "/remote.php/dav/files/ann lee/";

    #[test]
    fn reads_what_nextcloud_answers() {
        let text = include_str!("../tests/fixtures/nextcloud-propfind.xml");
        let resources = parse_multistatus(text, ROOT).expect("multistatus");
        let paths: Vec<_> = resources
            .iter()
            .map(|resource| resource.entry.path.as_str())
            .collect();
        assert_eq!(paths, ["", "Work & more", "plan ü.docx", "team/view.xlsx"]);
        assert!(resources[0].entry.is_folder && resources[1].entry.is_folder);
        assert!(resources[1].entry.can_write);

        let plan = &resources[2];
        assert_eq!(plan.entry.size, 1234);
        assert_eq!(plan.entry.revision, "\"5f2a\"");
        assert_eq!(
            plan.entry.modified,
            Some(UNIX_EPOCH + Duration::from_secs(1_766_361_600))
        );
        assert!(plan.entry.can_write && !plan.entry.is_external);
        assert_eq!(plan.lock_owner.as_deref(), Some("Bo"));

        let view = &resources[3];
        assert!(!view.entry.can_write && view.entry.is_external);
        assert_eq!(view.lock_owner, None);
    }

    #[test]
    fn refuses_answers_that_are_no_multistatus() {
        for text in ["", "<html></html>", "<d:multistatus>", "not xml"] {
            assert_eq!(parse_multistatus(text, ROOT), None, "{text}");
        }
    }

    #[test]
    fn escapes_names() {
        let path = DocumentPath::parse("a b/ü?#%.docx").expect("path");
        assert_eq!(encode_path(&path), "a%20b/%C3%BC%3F%23%25.docx");
        assert_eq!(escape("<a & \"b\"\u{1}>"), "&lt;a &amp; &quot;b&quot;&gt;");
    }
}
