use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

static SAVE_SEQUENCE: AtomicU64 = AtomicU64::new(1);

pub fn load_document(path: &Path) -> Result<String, String> {
    match document_format(path)? {
        DocumentFormat::Docx => read_docx(path),
        DocumentFormat::Text => {
            std::fs::read_to_string(path).map_err(|e| format!("Dosya okunamadı: {}", e))
        }
    }
}

pub fn save_document(path: &Path, content: &str) -> Result<(), String> {
    let format = document_format(path)?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document");
    let temp_path = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        SAVE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let result = match format {
        DocumentFormat::Docx => write_docx(&temp_path, content),
        DocumentFormat::Text => {
            std::fs::write(&temp_path, content).map_err(|e| format!("Dosya kaydedilemedi: {}", e))
        }
    };
    if let Err(err) = result {
        let _ = std::fs::remove_file(&temp_path);
        return Err(err);
    }
    if let Err(err) = std::fs::rename(&temp_path, path) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(format!("Dosya kaydedilemedi: {}", err));
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum DocumentFormat {
    Docx,
    Text,
}

fn document_format(path: &Path) -> Result<DocumentFormat, String> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "docx" => Ok(DocumentFormat::Docx),
        "txt" | "md" => Ok(DocumentFormat::Text),
        ext => Err(format!(
            "Desteklenmeyen dosya türü: .{ext}. DOCX, TXT veya MD kullanın."
        )),
    }
}

fn read_docx(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("DOCX açılamadı: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Geçersiz DOCX arşivi: {}", e))?;

    let mut xml = String::new();
    {
        let mut doc_file = archive
            .by_name("word/document.xml")
            .map_err(|_| "DOCX içinde word/document.xml bulunamadı".to_string())?;
        doc_file
            .read_to_string(&mut xml)
            .map_err(|e| format!("XML okunamadı: {}", e))?;
    }

    Ok(extract_text_from_word_xml(&xml))
}

fn extract_text_from_word_xml(xml: &str) -> String {
    let mut result = String::new();
    let mut in_text = false;
    let mut seen_paragraph = false;
    let mut current_text = String::new();
    let mut rest = xml;

    while let Some(lt_idx) = rest.find('<') {
        if in_text {
            current_text.push_str(&rest[..lt_idx]);
        }
        let after_lt = &rest[lt_idx + 1..];
        if let Some(comment_body) = after_lt.strip_prefix("!--") {
            let Some(end_comment) = comment_body.find("-->") else {
                break;
            };
            rest = &comment_body[end_comment + 3..];
            continue;
        }
        let Some(gt_idx) = after_lt.find('>') else {
            break;
        };
        let inner = &after_lt[..gt_idx];
        let is_self_closing = inner.ends_with('/');
        let trimmed = inner.trim_end_matches('/').trim();
        let tag_name = trimmed.split_whitespace().next().unwrap_or("");

        match tag_name {
            "w:p" => {
                if seen_paragraph {
                    result.push('\n');
                }
                seen_paragraph = true;
            }
            "w:t" if !is_self_closing => {
                in_text = true;
                current_text.clear();
            }
            "/w:t" => {
                if in_text {
                    in_text = false;
                    result.push_str(&unescape_xml(&current_text));
                    current_text.clear();
                }
            }
            "w:br" | "w:cr" => {
                result.push('\n');
            }
            "w:tab" => {
                result.push('\t');
            }
            _ => {}
        }

        rest = &after_lt[gt_idx + 1..];
    }

    result
}

fn unescape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;

    while let Some(amp_idx) = rest.find('&') {
        out.push_str(&rest[..amp_idx]);
        let after_amp = &rest[amp_idx + 1..];
        if let Some(semi_idx) = after_amp.find(';') {
            let entity = &after_amp[..semi_idx];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => {
                    entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                }
                _ => None,
            };

            if let Some(ch) = decoded {
                out.push(ch);
                rest = &after_amp[semi_idx + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after_amp;
    }

    out.push_str(rest);
    out
}

fn is_valid_xml_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF
    )
}

fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if !is_valid_xml_char(ch) {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn write_paragraph_runs(out: &mut String, line: &str) {
    let mut first = true;
    for segment in line.split('\t') {
        if !first {
            out.push_str("<w:tab/>");
        }
        first = false;
        out.push_str("<w:t xml:space=\"preserve\">");
        out.push_str(&escape_xml(segment));
        out.push_str("</w:t>");
    }
}

fn write_docx(path: &Path, content: &str) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("Dosya oluşturulamadı: {}", e))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // 1. [Content_Types].xml
    zip.start_file("[Content_Types].xml", options)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#,
    )
    .map_err(|e| e.to_string())?;

    // 2. _rels/.rels
    zip.start_file("_rels/.rels", options)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#,
    )
    .map_err(|e| e.to_string())?;

    // 3. word/document.xml
    zip.start_file("word/document.xml", options)
        .map_err(|e| e.to_string())?;
    let mut doc_xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
"#,
    );

    for line in content.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        doc_xml.push_str("    <w:p><w:r>");
        write_paragraph_runs(&mut doc_xml, line);
        doc_xml.push_str("</w:r></w:p>\n");
    }

    doc_xml.push_str(
        r#"  </w:body>
</w:document>"#,
    );

    zip.write_all(doc_xml.as_bytes())
        .map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_docx_roundtrip() {
        let test_path = std::env::temp_dir().join("test_typwriter.docx");
        let sample_text = "İstanbul'da bir daktilo sesi...\nŞömine çıtırtısı ve yağmur eşliğinde 1984 romanı.\nÖzel karakterler: <test> & \"alıntı\" 'tek tırnak'.";

        assert!(save_document(&test_path, sample_text).is_ok());
        let loaded = load_document(&test_path).expect("DOCX yüklenemedi");
        assert_eq!(sample_text, loaded);

        let _ = fs::remove_file(&test_path);
    }

    #[test]
    fn test_docx_preserves_blank_lines_entities_tabs_and_strips_invalid_xml() {
        let test_path = std::env::temp_dir().join("test_typwriter_blanks.docx");
        let sample_text = "Birinci paragraf\tsekme\n\nÜçüncü paragraf &lt;escaped&gt;\n";
        let input_with_ctrl =
            "Birinci paragraf\tsekme\u{0000}\u{000B}\n\nÜçüncü paragraf &lt;escaped&gt;\n";

        assert!(save_document(&test_path, input_with_ctrl).is_ok());
        let loaded = load_document(&test_path).expect("DOCX yüklenemedi");
        assert_eq!(sample_text, loaded);

        let _ = fs::remove_file(&test_path);
    }

    #[test]
    fn test_extract_word_xml_ignores_comments_and_non_text_t_tags() {
        let xml = r#"<w:document><w:body>
            <!-- <w:p><w:r><w:t>Yoksay</w:t></w:r></w:p> -->
            <w:p><w:r><w:t>Merhaba</w:t><w:tab/><w:t/> <w:t>Dünya</w:t></w:r></w:p>
            <w:p/>
            <w:tbl><w:tr><w:tc><w:p><w:r><w:t>Hücre &amp;lt; &#65; &#x42;</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
        </w:body></w:document>"#;

        let extracted = extract_text_from_word_xml(xml);
        assert_eq!(extracted, "Merhaba\tDünya\n\nHücre &lt; A B");
    }

    #[test]
    fn test_txt_roundtrip() {
        let test_path = std::env::temp_dir().join("test_typwriter.txt");
        let sample_text = "Düz metin belgesi test satırı.\nİkinci satır.";

        assert!(save_document(&test_path, sample_text).is_ok());
        let loaded = load_document(&test_path).expect("TXT yüklenemedi");
        assert_eq!(sample_text, loaded);

        let _ = fs::remove_file(&test_path);
    }
}
