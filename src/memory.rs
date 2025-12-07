pub struct Memory {
    pub data: Vec<u8>,
}

impl Memory {
    pub fn new() -> Self {
        Memory { data: Vec::new() }
    }

    pub fn access(&mut self, offset: usize, size: usize) -> &[u8] {
        if offset + size > self.data.len() {
            self.data.resize(offset + size, 0);
        }
        &self.data[offset..offset + size]
    }

    pub fn store(&mut self, offset: usize, value: &[u8]) {
        let end = offset + value.len();
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[offset..end].copy_from_slice(value);
    }

    pub fn load_32bytes(&mut self, offset: usize) -> [u8; 32] {
        if offset + 32 > self.data.len() {
            self.data.resize(offset + 32, 0);
        }
        let mut result = [0u8; 32];
        result.copy_from_slice(&self.data[offset..offset + 32]);
        result
    }

    pub fn store_32bytes(&mut self, offset: usize, value: [u8; 32]) {
        if offset + 32 > self.data.len() {
            self.data.resize(offset + 32, 0);
        }
        self.data[offset..offset + 32].copy_from_slice(&value);
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }
}
