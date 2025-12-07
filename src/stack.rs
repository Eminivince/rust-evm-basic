use crate::error::EVMError;

pub struct Stack<T> {
    pub data: Vec<T>,
}

impl<T> Stack<T> {
    const MAXIMUM_STACK_SIZE: usize = 1024;

    pub fn new() -> Self {
        Stack { data: Vec::new() }
    }

    pub fn push(&mut self, item: T) -> Result<(), EVMError> {
        if self.data.len() >= Self::MAXIMUM_STACK_SIZE {
            return Err(EVMError::StackOverflow);
        }
        self.data.push(item);
        Ok(())
    }

    pub fn pop(&mut self) -> Result<T, EVMError> {
        if self.is_empty() {
            return Err(EVMError::StackUnderflow);
        }
        Ok(self.data.pop().unwrap())
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn get_all(&self) -> &Vec<T> {
        &self.data
    }

    pub fn pop_unchecked(&mut self) -> Option<T> {
        self.data.pop()
    }
}
