use wasm_bindgen::prelude::*;
use web_sys::console;

#[wasm_bindgen]
pub struct FileProcessor {
    data: Vec<u8>,
}

#[wasm_bindgen]
impl FileProcessor {
    #[wasm_bindgen(constructor)]
    pub fn new() -> FileProcessor {
        FileProcessor { data: Vec::new() }
    }

    pub fn load_data(&mut self, data: &[u8]) {
        self.data = data.to_vec();
        console::log_1(&format!("Loaded {} bytes", self.data.len()).into());
    }

    pub fn process_data(&self) -> Vec<u8> {
        console::log_1(&"Processing data...".into());
        
        // Example processing: convert to uppercase if it's text
        let processed: Vec<u8> = self.data.iter()
            .map(|&byte| {
                if byte.is_ascii_lowercase() {
                    byte.to_ascii_uppercase()
                } else {
                    byte
                }
            })
            .collect();
        
        console::log_1(&format!("Processed {} bytes", processed.len()).into());
        processed
    }

    pub fn get_stats(&self) -> String {
        format!(
            "Size: {} bytes, First 10 bytes: {:?}",
            self.data.len(),
            &self.data[..self.data.len().min(10)]
        )
    }
}

// Helper function to process file directly
#[wasm_bindgen]
pub fn process_file(data: &[u8]) -> Vec<u8> {
    let mut processor = FileProcessor::new();
    processor.load_data(data);
    processor.process_data()
}

// Convert an SRT file (as text) into a plain TXT string by removing
// numbering and timestamp lines and stripping basic HTML tags.
fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for c in input.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                // skip the '>' itself
            }
            _ => {
                if !in_tag {
                    out.push(c);
                }
            }
        }
    }
    out
}

fn is_numeric_line(s: &str) -> bool {
    let trimmed = s.trim();
    !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit())
}

fn is_timestamp_line(s: &str) -> bool {
    // A simple heuristic: SRT timestamp lines contain "-->"
    s.contains("-->")
}

fn srt_to_plain_text(s: &str) -> String {
    let mut out_lines: Vec<String> = Vec::new();
    let mut current_block: Vec<String> = Vec::new();

    for raw_line in s.lines() {
        let line = raw_line.trim();

        if line.is_empty() {
            // block separator — flush current block if any
            if !current_block.is_empty() {
                out_lines.push(current_block.join(" ").trim().to_string());
                current_block.clear();
            }
            continue;
        }

        if is_numeric_line(line) || is_timestamp_line(line) {
            // skip numbering and timestamps
            continue;
        }

        // This is a caption text line — strip tags and keep
        let cleaned = strip_tags(line);
        if !cleaned.trim().is_empty() {
            current_block.push(cleaned);
        }
    }

    if !current_block.is_empty() {
        out_lines.push(current_block.join(" ").trim().to_string());
    }

    // Join caption blocks with two newlines to keep paragraph breaks.
    out_lines.join("\n\n")
}

#[wasm_bindgen]
pub fn srt_to_txt(s: &str) -> String {
    srt_to_plain_text(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_tags() {
        let input = "Hello <i>world</i>! <b>Bold</b>";
        assert_eq!(strip_tags(input), "Hello world! Bold");
    }

    #[test]
    fn test_srt_simple() {
        let s = r#"1
00:00:01,000 --> 00:00:04,000
Hello world

2
00:00:05,000 --> 00:00:07,000
This is <i>a</i> test
"#;

        let txt = srt_to_plain_text(s);
        let expected = "Hello world\n\nThis is a test";
        assert_eq!(txt, expected);
    }

    #[test]
    fn test_srt_with_multiple_lines_in_block() {
        let s = r#"1
00:00:01,000 --> 00:00:04,000
Line one
Line two

"#;
        let txt = srt_to_plain_text(s);
        assert_eq!(txt, "Line one Line two");
    }
}