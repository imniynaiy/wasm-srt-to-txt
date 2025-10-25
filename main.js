import init, { FileProcessor, process_file, srt_to_txt } from './pkg/wasm_file_processor.js';

class WASMFileProcessor {
    constructor() {
        this.wasmModule = null;
        this.processor = null;
        this.currentFile = null;
        this.processedData = null;
        
        this.initializeWASM();
        this.setupEventListeners();
    }

    async initializeWASM() {
        try {
            await init();
            this.wasmModule = { FileProcessor, process_file, srt_to_txt };
            this.updateStatus('WASM loaded successfully!', 'success');
        } catch (error) {
            console.error('Failed to load WASM:', error);
            this.updateStatus('Failed to load WASM module', 'error');
        }
    }

    setupEventListeners() {
        const fileInput = document.getElementById('fileInput');
        const processBtn = document.getElementById('processBtn');
        const downloadBtn = document.getElementById('downloadBtn');

        fileInput.addEventListener('change', (e) => this.handleFileSelect(e));
        processBtn.addEventListener('click', () => this.processFile());
        downloadBtn.addEventListener('click', () => this.downloadResult());
    }

    handleFileSelect(event) {
        const file = event.target.files[0];
        if (!file) return;

        this.currentFile = file;
        this.processedData = null;
        
        this.updateFileInfo(file);
        document.getElementById('processBtn').disabled = false;
        document.getElementById('downloadBtn').disabled = true;
        
        this.updateStatus('File selected. Click "Process File" to continue.', 'info');
    }

    updateFileInfo(file) {
        const fileInfo = document.getElementById('fileInfo');
        fileInfo.innerHTML = `
            <strong>File Name:</strong> ${file.name}<br>
            <strong>File Size:</strong> ${this.formatFileSize(file.size)}<br>
            <strong>File Type:</strong> ${file.type || 'Unknown'}
        `;
    }

    async processFile() {
        if (!this.currentFile || !this.wasmModule) {
            this.updateStatus('Please select a file first', 'error');
            return;
        }

        try {
            this.updateStatus('Processing file...', 'info');
            
            // If it's an SRT file, read as text and convert to TXT via WASM
            const filename = (this.currentFile.name || '').toLowerCase();
            if (filename.endsWith('.srt')) {
                const srtText = await this.currentFile.text();
                // Call the exported wasm function which returns a JS string
                const txt = this.wasmModule.srt_to_txt(srtText);
                this.processedData = txt; // keep as string for download
                document.getElementById('processingInfo').innerHTML = `
                    <strong>Processing:</strong> Converted SRT to TXT
                `;
            } else {
                alert('Unsupported file type. Please upload an SRT file.');
                return;
            }
            
            document.getElementById('downloadBtn').disabled = false;
            this.updateStatus('File processed successfully! Click "Download Result" to save.', 'success');
            
        } catch (error) {
            console.error('Processing error:', error);
            this.updateStatus('Error processing file', 'error');
        }
    }

    downloadResult() {
        if (!this.processedData) {
            this.updateStatus('No processed data available', 'error');
            return;
        }

        try {
                let blob;
                let downloadName = `processed_${this.currentFile.name}`;

                if (typeof this.processedData === 'string') {
                    blob = new Blob([this.processedData], { type: 'text/plain;charset=utf-8' });
                    // Ensure .txt extension for SRT conversions
                    const baseName = this.currentFile.name.replace(/\.srt$/i, '');
                    downloadName = `processed_${baseName || 'file'}.txt`;
                } else {
                    blob = new Blob([this.processedData]);
                }

                const url = URL.createObjectURL(blob);

                const a = document.createElement('a');
                a.href = url;
                a.download = downloadName;
            document.body.appendChild(a);
            a.click();
            document.body.removeChild(a);
            
            URL.revokeObjectURL(url);
            this.updateStatus('File downloaded successfully!', 'success');
            
        } catch (error) {
            console.error('Download error:', error);
            this.updateStatus('Error downloading file', 'error');
        }
    }

    updateStatus(message, type) {
        const statusElement = document.getElementById('statusMessage');
        statusElement.textContent = message;
        statusElement.className = `status-${type}`;
    }

    formatFileSize(bytes) {
        if (bytes === 0) return '0 Bytes';
        const k = 1024;
        const sizes = ['Bytes', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    }
}

// Initialize the application when the page loads
document.addEventListener('DOMContentLoaded', () => {
    new WASMFileProcessor();
});