//! Word, Excel and PowerPoint since 2007. Strict files use other namespaces, so only the names
//! count.

use roxmltree::Node;

use crate::archive::{Archive, parse};
use crate::{Text, TextError};

pub fn document(archive: &mut Archive, text: &mut Text) -> Result<(), TextError> {
    if let Some(part) = archive.part("word/document.xml")? {
        paragraphs(parse(&part)?.root_element(), text);
    }
    Ok(())
}

pub fn slides(archive: &mut Archive, text: &mut Text) -> Result<(), TextError> {
    for name in archive.numbered("ppt/slides/slide") {
        if text.is_full() {
            break;
        }
        if let Some(part) = archive.part(&name)? {
            paragraphs(parse(&part)?.root_element(), text);
        }
    }
    Ok(())
}

/// Both formats keep text in `t` inside paragraphs, `p`.
fn paragraphs(root: Node<'_, '_>, text: &mut Text) {
    for node in root.descendants() {
        match node.tag_name().name() {
            "p" => text.end_line(),
            "t" => text.push(node.text().unwrap_or_default()),
            "tab" | "br" | "cr" => text.push(" "),
            _ => {}
        }
    }
    text.end_line();
}

/// A line for each row, with tabs between the cells.
pub fn workbook(archive: &mut Archive, text: &mut Text) -> Result<(), TextError> {
    let shared = match archive.part("xl/sharedStrings.xml")? {
        Some(part) => parse(&part)?
            .root_element()
            .children()
            .filter(|node| node.tag_name().name() == "si")
            .map(string)
            .collect(),
        None => Vec::new(),
    };
    for name in archive.numbered("xl/worksheets/sheet") {
        if text.is_full() {
            break;
        }
        let Some(part) = archive.part(&name)? else {
            continue;
        };
        for node in parse(&part)?.descendants() {
            if text.is_full() {
                break;
            }
            match node.tag_name().name() {
                "row" => text.end_line(),
                "c" => cell(node, &shared, text),
                _ => {}
            }
        }
        text.end_line();
    }
    Ok(())
}

fn cell(node: Node<'_, '_>, shared: &[String], text: &mut Text) {
    let value = || {
        let value = node.children().find(|part| part.tag_name().name() == "v");
        value.and_then(|value| value.text()).unwrap_or_default()
    };
    let inline;
    let content = match node.attribute("t") {
        // Many cells may name one long string, so it is not copied.
        Some("s") => {
            let at = value().parse::<usize>().ok();
            at.and_then(|at| shared.get(at)).map_or("", String::as_str)
        }
        Some("inlineStr") => {
            inline = string(node);
            &inline
        }
        _ => value(),
    };
    if !content.is_empty() {
        text.push(content);
        text.push("\t");
    }
}

/// The text of a string without its reading aids (`rPh`).
fn string(node: Node<'_, '_>) -> String {
    node.descendants()
        .filter(|part| part.tag_name().name() == "t")
        .filter(|part| {
            part.parent()
                .is_none_or(|parent| parent.tag_name().name() != "rPh")
        })
        .filter_map(|part| part.text())
        .collect()
}
