use std::io::{Cursor, Write};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;

fn archive(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in parts {
        zip.start_file(*name, SimpleFileOptions::default())
            .expect("started");
        zip.write_all(content.as_bytes()).expect("written");
    }
    zip.finish().expect("an archive").into_inner()
}

#[test]
fn reads_word_documents() {
    let file = archive(&[(
        "word/document.xml",
        r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t>UPS </w:t></w:r><w:r><w:t>battery</w:t>
        </w:r></w:p><w:p/><w:p><w:r><w:t>a</w:t><w:tab/><w:t>b &amp; c</w:t></w:r></w:p></w:body>
        </w:document>"#,
    )]);
    assert_eq!(read("docx", file).expect("text"), "UPS battery\na b & c");
}

#[test]
fn reads_workbooks_row_by_row() {
    let file = archive(&[
        (
            "xl/sharedStrings.xml",
            "<sst><si><t>Item</t></si><si><r><t>Bat</t></r><r><t>tery</t></r>\
             <rPh><t>x</t></rPh></si></sst>",
        ),
        (
            "xl/worksheets/sheet10.xml",
            "<w><row><c><v>10</v></c></row></w>",
        ),
        (
            "xl/worksheets/sheet2.xml",
            r#"<w><row><c t="s"><v>0</v></c><c t="s"><v>1</v></c></row>
            <row><c/><c><v>40.5</v></c><c t="inlineStr"><is><t>EUR</t></is></c>
            <c t="s"><v>99</v></c></row></w>"#,
        ),
    ]);
    assert_eq!(
        read("xlsx", file).expect("text"),
        "Item\tBattery\t\n40.5\tEUR\t\n10"
    );
}

#[test]
fn reads_slides_in_order() {
    let slide =
        |text| format!(r#"<p:sld xmlns:p="p" xmlns:a="a"><a:p><a:t>{text}</a:t></a:p></p:sld>"#);
    let file = archive(&[
        ("ppt/slides/slide10.xml", &slide("ten")),
        ("ppt/slides/slide2.xml", &slide("two")),
        ("ppt/slides/_rels/slide2.xml.rels", "<x/>"),
    ]);
    assert_eq!(read("pptx", file).expect("text"), "two\nten");
}

#[test]
fn reads_open_documents() {
    let content = r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
        xmlns:text="t" xmlns:table="b"><office:body>
        <text:h>Plan</text:h><text:p>for<text:s/>the <text:span>UPS</text:span></text:p>
        <table:table-row><table:table-cell><text:p>a</text:p></table:table-cell>
        <table:table-cell><text:p>b</text:p></table:table-cell></table:table-row>
        </office:body></office:document-content>"#;
    let expected = "Plan\nfor the UPS\na\tb";
    let file = archive(&[("content.xml", content)]);
    assert_eq!(read("odt", file).expect("text"), expected);
    assert_eq!(read("fodt", content.into()).expect("text"), expected);
}

#[test]
fn takes_no_harm_from_broken_files() {
    assert!(read("docx", b"no archive".to_vec()).is_err());
    assert!(read("docx", archive(&[("word/document.xml", "<a>")])).is_err());
    let entity = r#"<!DOCTYPE a [<!ENTITY x "x">]><a>&x;</a>"#;
    assert!(read("docx", archive(&[("word/document.xml", entity)])).is_err());
    // Packs to a few kilobytes.
    let bomb = format!("<a>{}</a>", " ".repeat(17 * 1024 * 1024));
    let refused = read("docx", archive(&[("word/document.xml", &bomb)]));
    assert!(matches!(refused, Err(TextError::TooLarge)));

    assert_eq!(read("docx", archive(&[])).expect("nothing"), "");
    assert_eq!(read("doc", b"binary".to_vec()).expect("nothing"), "");
    let long = "\u{fc}".repeat(MAX_TEXT);
    assert_eq!(read("csv", long.into()).expect("text").len(), MAX_TEXT);
}

#[test]
fn stops_at_the_most_text_of_a_workbook() {
    let long = "a".repeat(10_000_000);
    let shared = format!("<sst><si><t>{long}</t></si></sst>");
    let cells = r#"<c t="s"><v>0</v></c>"#.repeat(200_000);
    let file = archive(&[
        ("xl/sharedStrings.xml", &shared),
        ("xl/worksheets/sheet1.xml", &format!("<w>{cells}</w>")),
    ]);
    assert_eq!(read("xlsx", file).expect("text").len(), MAX_TEXT);
}
