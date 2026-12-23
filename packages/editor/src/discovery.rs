use std::collections::HashMap;

use inkspace_core::{DocumentKind, EditorAction};
use roxmltree::{Document, Node};
use url::Url;
use url::form_urlencoded::byte_serialize;

use crate::proof::PublicKey;

/// What the editor says about itself at `/hosting/discovery`.
#[derive(Debug, Default)]
pub struct Discovery {
    /// The page templates for editing and for viewing, by extension.
    pages: HashMap<String, EditorAction>,
    /// The key that signs requests, then the one before it. Empty when the editor signs nothing.
    pub keys: Vec<PublicKey>,
}

impl Discovery {
    /// `None` when `text` is no discovery document, or has a key that cannot be read.
    pub fn parse(text: &str) -> Option<Self> {
        let document = Document::parse(text).ok()?;
        let root = document.root_element();
        if !root.has_tag_name("wopi-discovery") {
            return None;
        }
        let mut discovery = Self::default();
        for node in root.descendants() {
            if node.has_tag_name("action") {
                discovery.add_action(node);
            } else if node.has_tag_name("proof-key") {
                let key = |modulus, exponent| {
                    PublicKey::parse(node.attribute(modulus)?, node.attribute(exponent)?)
                };
                let current = key("modulus", "exponent");
                // Without its key, requests of anybody would pass for those of the editor.
                if current.is_none() && node.attribute("modulus").is_some_and(|key| !key.is_empty())
                {
                    return None;
                }
                discovery.keys.extend(current);
                discovery.keys.extend(key("oldmodulus", "oldexponent"));
            }
        }
        Some(discovery)
    }

    fn add_action(&mut self, node: Node<'_, '_>) {
        let (Some(name), Some(extension), Some(page)) = (
            node.attribute("name"),
            node.attribute("ext"),
            node.attribute("urlsrc"),
        ) else {
            return;
        };
        let pages = self.pages.entry(extension.to_lowercase()).or_default();
        match name {
            "edit" => pages.edit = Some(page.to_owned()),
            "view" => pages.view = Some(page.to_owned()),
            _ => {}
        }
    }

    /// The types of files the library has that the editor changes, and those it only shows.
    pub fn extensions(&self) -> (Vec<String>, Vec<String>) {
        let mut known: Vec<_> = self
            .pages
            .iter()
            .filter(|(extension, _)| DocumentKind::of(&format!("a.{extension}")).is_some())
            .collect();
        known.sort_by_key(|(extension, _)| *extension);
        let (editable, viewable): (Vec<_>, Vec<_>) = known
            .into_iter()
            .partition(|(_, pages)| pages.edit.is_some());
        let names = |pages: Vec<(&String, _)>| {
            let names = pages.into_iter().map(|(extension, _)| extension.clone());
            names.collect()
        };
        (names(editable), names(viewable))
    }

    /// The pages for a file at `wopi_source`, under the address people reach the editor at.
    pub fn action(&self, extension: &str, public_url: &Url, wopi_source: &str) -> EditorAction {
        let Some(pages) = self.pages.get(extension) else {
            return EditorAction::default();
        };
        let fill = |page: &Option<String>| {
            page.as_ref()
                .and_then(|page| fill(page, public_url, wopi_source))
        };
        let edit = fill(&pages.edit);
        EditorAction {
            // Some editors list no page for viewing: theirs also shows files read only.
            view: fill(&pages.view).or_else(|| edit.clone()),
            edit,
        }
    }
}

/// Fills in a template such as `https://host/edit?<ui=UI_LLCC&><wopisrc=WOPI_SOURCE&>`.
fn fill(template: &str, public_url: &Url, wopi_source: &str) -> Option<String> {
    let mut page = String::new();
    let mut source_key = "WOPISrc";
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('<') {
        let (placeholder, after) = after.split_once('>')?;
        page.push_str(before);
        if let Some((key, _)) = placeholder.split_once("=WOPI_SOURCE") {
            source_key = key;
        }
        rest = after;
    }
    page.push_str(rest);

    // The editor builds these from the address it was asked at, which people may not reach.
    let page = Url::parse(&page).ok()?;
    let query = page.query().unwrap_or_default().trim_matches('&');
    let separator = if query.is_empty() { "" } else { "&" };
    let source: String = byte_serialize(wopi_source.as_bytes()).collect();
    Some(format!(
        "{}{}?{query}{separator}{source_key}={source}",
        public_url.as_str().trim_end_matches('/'),
        page.path()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"<?xml version="1.0"?><wopi-discovery><net-zone name="external-http">
        <app name="Word">
        <action name="view" ext="docx" urlsrc="http://eo/word/view?&lt;ui=UI_LLCC&amp;&gt;&lt;wopisrc=WOPI_SOURCE&amp;&gt;&amp;"/>
        <action name="edit" ext="docx" urlsrc="http://eo/word/edit?&lt;ui=UI_LLCC&amp;&gt;&lt;wopisrc=WOPI_SOURCE&amp;&gt;&amp;"/>
        <action name="view" ext="doc" urlsrc="http://eo/word/view?a=1&amp;"/>
        <action name="edit" ext="odt" urlsrc="http://eo/browser/cool.html?"/>
        </app></net-zone></wopi-discovery>"#;

    #[test]
    fn builds_the_pages_of_a_file() {
        let discovery = Discovery::parse(TEXT).expect("discovery");
        let public = Url::parse("https://office.example.com").expect("address");
        let action = |extension| discovery.action(extension, &public, "http://ink/wopi/files/1");
        let source = "http%3A%2F%2Fink%2Fwopi%2Ffiles%2F1";
        let page = |path: &str| Some(format!("https://office.example.com{path}={source}"));

        assert_eq!(action("docx").edit, page("/word/edit?wopisrc"));
        assert_eq!(action("docx").view, page("/word/view?wopisrc"));
        assert_eq!(action("doc").edit, None);
        assert_eq!(action("doc").view, page("/word/view?a=1&WOPISrc"));
        assert_eq!(action("odt").view, page("/browser/cool.html?WOPISrc"));
        assert_eq!(action("zip"), EditorAction::default());
        let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        assert_eq!(
            discovery.extensions(),
            (names(&["docx", "odt"]), names(&["doc"]))
        );
    }

    #[test]
    fn refuses_other_documents() {
        assert!(Discovery::parse("<html/>").is_none());
        assert!(Discovery::parse("bad gateway").is_none());
    }

    #[test]
    fn a_key_that_cannot_be_read_is_not_taken_for_no_key() {
        let parse = |attributes: &str| {
            Discovery::parse(&format!(
                "<wopi-discovery><proof-key {attributes}/></wopi-discovery>"
            ))
        };
        for attributes in ["", r#"modulus="" exponent="""#] {
            let discovery = parse(attributes).expect("signs nothing");
            assert!(discovery.keys.is_empty(), "{attributes}");
        }
        for attributes in [
            r#"modulus="AQAB" exponent="AQAB""#,
            r#"modulus="AQAB" exponent="AQAB" oldmodulus="" oldexponent="""#,
        ] {
            assert_eq!(parse(attributes).expect("a key").keys.len(), 1);
        }
        for attributes in [
            r#"modulus="AQAB""#,
            r#"modulus="?" exponent="AQAB""#,
            r#"modulus="?" exponent="AQAB" oldmodulus="AQAB" oldexponent="AQAB""#,
        ] {
            assert!(parse(attributes).is_none(), "{attributes}");
        }
    }
}
