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