//! OpenDocument: text, spreadsheets and presentations share one form.

use roxmltree::{Document, Node};

use crate::Text;

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

pub fn content(document: &Document<'_>, text: &mut Text) {
    let body = document
        .descendants()
        .find(|node| node.has_tag_name((OFFICE, "body")));
    if let Some(body) = body {
        for node in body.descendants() {
            visit(node, text);
        }
    }
}

fn visit(node: Node<'_, '_>, text: &mut Text) {
    if node.is_text() {
        let content = node.text().unwrap_or_default();
        // Between elements there is only the layout of the file.
        if !content.trim().is_empty() {
            text.push(content);
        }
        return;
    }
    match node.tag_name().name() {
        "p" | "h" if !is_in_cell(node) => text.end_line(),
        "table-row" => text.end_line(),
        "table-cell" if !text.0.ends_with('\n') => text.push("\t"),
        "s" | "tab" | "line-break" => text.push(" "),
        _ => {}
    }
}

fn is_in_cell(node: Node<'_, '_>) -> bool {
    node.parent()
        .is_some_and(|parent| parent.tag_name().name() == "table-cell")
}
