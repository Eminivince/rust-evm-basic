use crate::error::EVMError;

pub struct Memory {
    pub data: Vec<u8>,
}

impl Memory {
    const MAX_MEMORY_SIZE: usize = 1024 * 1024 * 1024; // 1GB limit

    pub fn new() -> Self {
        Memory { data: Vec::new() }
    }

    pub fn access(&mut self, offset: usize, size: usize) -> Result<&[u8], EVMError> {
        // Check bounds before resizing
        if offset.saturating_add(size) > Self::MAX_MEMORY_SIZE {
            return Err(EVMError::InvalidMemoryAccess);
        }
        if offset + size > self.data.len() {
            self.data.resize(offset + size, 0);
        }
        Ok(&self.data[offset..offset + size])
    }

    pub fn store(&mut self, offset: usize, value: &[u8]) -> Result<(), EVMError> {
        let end = offset + value.len();
        if end > Self::MAX_MEMORY_SIZE {
            return Err(EVMError::InvalidMemoryAccess);
        }
        if end > self.data.len() {
            self.data.resize(end, 0);
        }
        self.data[offset..end].copy_from_slice(value);
        Ok(())
    }

    pub fn load_32bytes(&mut self, offset: usize) -> Result<[u8; 32], EVMError> {
        if offset.saturating_add(32) > Self::MAX_MEMORY_SIZE {
            return Err(EVMError::InvalidMemoryAccess);
        }
        if offset + 32 > self.data.len() {
            self.data.resize(offset + 32, 0);
        }
        let mut result = [0u8; 32];
        result.copy_from_slice(&self.data[offset..offset + 32]);
        Ok(result)
    }

    pub fn store_32bytes(&mut self, offset: usize, value: [u8; 32]) -> Result<(), EVMError> {
        if offset.saturating_add(32) > Self::MAX_MEMORY_SIZE {
            return Err(EVMError::InvalidMemoryAccess);
        }
        if offset + 32 > self.data.len() {
            self.data.resize(offset + 32, 0);
        }
        self.data[offset..offset + 32].copy_from_slice(&value);
        Ok(())
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }
}
