use crate::constants::OPCODES::{self, *};
use crate::error::EVMError;
use crate::memory::Memory;
use crate::stack::Stack;
use crate::storage::Storage;
use ethnum::U256;

pub struct EVM {
    pub stack: Stack<U256>,
    pub memory: Memory,
    pub storage: Storage,
    pub pc: usize,
    pub gas: u64,
    pub stop_flag: bool,
    pub revert_flag: bool,
    pub return_data: Vec<u8>,
    pub logs: Vec<(U256, Vec<u8>)>,
    pub value: u128,
    pub program: Vec<u8>,
    pub calldata: Vec<u8>,
}

impl EVM {
    pub fn new(program: Vec<u8>, gas: u64, value: u128, calldata: Vec<u8>) -> Self {
        Self {
            pc: 0,
            stack: Stack::new(),
            memory: Memory::new(),
            storage: Storage::new(),
            program,
            gas,
            value,
            calldata,
            stop_flag: false,
            revert_flag: false,
            return_data: Vec::new(),
            logs: Vec::new(),
        }
    }

    pub fn peek(&self) -> Option<u8> {
        self.program.get(self.pc).copied()
    }

    pub fn gas_decrease(&mut self, amount: u64) -> Result<(), EVMError> {
        self.gas = self.gas.checked_sub(amount).ok_or(EVMError::OutOfGas)?;
        Ok(())
    }

    pub fn should_execute_next_opcode(&self) -> bool {
        if self.stop_flag || self.revert_flag || self.pc >= self.program.len() {
            false
        } else {
            true
        }
    }

    pub fn stop(&mut self) {
        self.stop_flag = true;
    }

    pub fn call(&mut self, destination: U256, value: U256, data: Vec<u8>) -> U256 {
        // In a full fledged EVM, here we would call the destination contract
        U256::ZERO
    }

    fn validate_jump_destination(&self, dest: usize) -> Result<(), EVMError> {
        if dest >= self.program.len() {
            return Err(EVMError::InvalidJumpDestination);
        }
        if self.program[dest] != 0x5b {
            return Err(EVMError::InvalidJumpDestination);
        }
        Ok(())
    }

    fn push_bytes(&mut self, op: u8) -> Result<usize, EVMError> {
        let num_bytes = (op - 0x5f) as usize;
        let start_pc = self.pc + 1;
        let end_pc = start_pc + num_bytes;

        if end_pc > self.program.len() {
            return Err(EVMError::InvalidMemoryAccess);
        }

        let bytes = &self.program[start_pc..end_pc];
        let mut value_bytes = [0u8; 32];
        let offset = 32 - bytes.len();
        value_bytes[offset..].copy_from_slice(bytes);
        let value = U256::from_be_bytes(value_bytes);

        self.stack.push(value)?;
        Ok(num_bytes)
    }

    pub fn run(&mut self) -> Result<(), EVMError> {
        while self.should_execute_next_opcode() {
            // Fetch the next opcode
            let op = self.peek().ok_or_else(|| EVMError::InvalidMemoryAccess)?;

            let opcode;
            let mut pc_increment = 1;

            match op {
                0x00 => opcode = OPCODES::STOP,
                0x01 => opcode = OPCODES::ADD,
                0x02 => opcode = OPCODES::MUL,
                0x03 => opcode = OPCODES::SUB,
                0x04 => opcode = OPCODES::DIV,
                0x05 => opcode = OPCODES::SDIV,
                0x10 => opcode = OPCODES::LT,
                0x11 => opcode = OPCODES::GT,
                0x14 => opcode = OPCODES::EQ,
                0x16 => opcode = OPCODES::AND,
                0x17 => opcode = OPCODES::OR,
                0x18 => opcode = OPCODES::XOR,
                0x35 => opcode = OPCODES::CALLDATALOAD,
                0x36 => opcode = OPCODES::CALLDATASIZE,
                0x37 => opcode = OPCODES::CALLDATACOPY,
                0x50 => opcode = OPCODES::POP,
                0x51 => opcode = OPCODES::MLOAD,
                0x52 => opcode = OPCODES::MSTORE,
                0x54 => opcode = OPCODES::SLOAD,
                0x55 => opcode = OPCODES::SSTORE,
                0x56 => opcode = OPCODES::JUMP,
                0x57 => opcode = OPCODES::JUMPI,
                0x59 => opcode = OPCODES::MSIZE,
                0x5b => opcode = OPCODES::JUMPDEST,
                0x60..=0x7f => {
                    let data_bytes = self.push_bytes(op)?;
                    pc_increment = data_bytes + 1; // +1 for opcode byte
                    self.pc += pc_increment;
                    continue;
                }
                0xa0 => opcode = OPCODES::LOG0,
                0xa1 => opcode = OPCODES::LOG1,
                0xa2 => opcode = OPCODES::LOG2,
                0xa3 => opcode = OPCODES::LOG3,
                0xa4 => opcode = OPCODES::LOG4,
                0xf1 => opcode = OPCODES::CALL,
                0xf3 => opcode = OPCODES::RETURN,
                0xfd => opcode = OPCODES::REVERT,
                0xff => opcode = OPCODES::SELFDESTRUCT,
                _ => return Err(EVMError::UnknownOpcode(op)),
            }

            match opcode {
                STOP => {
                    self.stop();
                }
                ADD => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    let result = b.wrapping_add(a);
                    self.stack.push(result)?;
                }
                SUB => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    let result = b.wrapping_sub(a);
                    self.stack.push(result)?;
                }
                MUL => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    let result = b.wrapping_mul(a);
                    self.stack.push(result)?;
                }
                DIV => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    let result = if a == U256::ZERO { U256::ZERO } else { b / a };
                    self.stack.push(result)?;
                }
                SDIV => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    let result = if a == U256::ZERO {
                        U256::ZERO
                    } else {
                        // Signed division - simplified for now
                        // @TODO: Implement proper signed division with two's complement
                        b / a
                    };
                    self.stack.push(result)?;
                }
                SLOAD => {
                    let key = self.stack.pop()?;
                    let (_is_warm, value) = self.storage.load(key);
                    self.stack.push(value.clone())?;
                }
                SSTORE => {
                    let key = self.stack.pop()?;
                    let value = self.stack.pop()?;
                    self.storage.store(key, value);
                }
                EQ => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    let result = if a == b { U256::ONE } else { U256::ZERO };
                    self.stack.push(result)?;
                }
                LT => {
                    let a = self.stack.pop()?; // top element (second value)
                    let b = self.stack.pop()?; // second element (first value)
                    let result = if b < a { U256::ONE } else { U256::ZERO };
                    self.stack.push(result)?;
                }
                GT => {
                    let a = self.stack.pop()?; // top element (second value)
                    let b = self.stack.pop()?; // second element (first value)
                    let result = if b > a { U256::ONE } else { U256::ZERO };
                    self.stack.push(result)?;
                }
                CALL => {
                    let _destination = self.stack.pop()?;
                    let _value = self.stack.pop()?;
                    let _data = vec![];
                    let result = self.call(U256::ZERO, U256::ZERO, _data);
                    self.stack.push(result)?;
                }
                RETURN => {
                    let offset = self.stack.pop()?;
                    let size = self.stack.pop()?;
                    let offset_usize = offset.as_usize();
                    let size_usize = size.as_usize();
                    self.return_data = self.memory.access(offset_usize, size_usize).to_vec();
                    self.stop();
                }
                REVERT => {
                    let offset = self.stack.pop()?;
                    let size = self.stack.pop()?;
                    let offset_usize = offset.as_usize();
                    let size_usize = size.as_usize();
                    self.return_data = self.memory.access(offset_usize, size_usize).to_vec();
                    self.revert_flag = true;
                }
                SELFDESTRUCT => {
                    let _beneficiary = self.stack.pop()?;
                    self.stop();
                }
                LOG0 => {
                    let _offset = self.stack.pop()?;
                    let _size = self.stack.pop()?;
                    self.logs.push((U256::ZERO, vec![]));
                }
                LOG1 => {
                    let _offset = self.stack.pop()?;
                    let _size = self.stack.pop()?;
                    let topic1 = self.stack.pop()?;
                    self.logs.push((topic1, vec![]));
                }
                LOG2 => {
                    let _offset = self.stack.pop()?;
                    let _size = self.stack.pop()?;
                    let _topic1 = self.stack.pop()?;
                    let _topic2 = self.stack.pop()?;
                    self.logs.push((U256::ZERO, vec![]));
                }
                LOG3 => {
                    let _offset = self.stack.pop()?;
                    let _size = self.stack.pop()?;
                    let _topic1 = self.stack.pop()?;
                    let _topic2 = self.stack.pop()?;
                    let _topic3 = self.stack.pop()?;
                    self.logs.push((U256::ZERO, vec![]));
                }
                LOG4 => {
                    let _offset = self.stack.pop()?;
                    let _size = self.stack.pop()?;
                    let _topic1 = self.stack.pop()?;
                    let _topic2 = self.stack.pop()?;
                    let _topic3 = self.stack.pop()?;
                    let _topic4 = self.stack.pop()?;
                    self.logs.push((U256::ZERO, vec![]));
                }
                CALLDATALOAD => {
                    let offset = self.stack.pop()?;
                    let offset_usize = offset.as_usize();
                    let mut bytes_32 = [0u8; 32];
                    if offset_usize < self.calldata.len() {
                        let copy_len = std::cmp::min(32, self.calldata.len() - offset_usize);
                        bytes_32[..copy_len]
                            .copy_from_slice(&self.calldata[offset_usize..offset_usize + copy_len]);
                    }
                    let value = U256::from_be_bytes(bytes_32);
                    self.stack.push(value)?;
                }
                CALLDATASIZE => {
                    let size = self.calldata.len();
                    self.stack.push(U256::from(size as u128))?;
                }
                CALLDATACOPY => {
                    let dest_offset = self.stack.pop()?;
                    let src_offset = self.stack.pop()?;
                    let size = self.stack.pop()?;
                    let dest_usize = dest_offset.as_usize();
                    let src_usize = src_offset.as_usize();
                    let size_usize = size.as_usize();

                    let copy_len =
                        std::cmp::min(size_usize, self.calldata.len().saturating_sub(src_usize));
                    if copy_len > 0 {
                        self.memory
                            .store(dest_usize, &self.calldata[src_usize..src_usize + copy_len]);
                    }
                    if copy_len < size_usize {
                        let zeros = vec![0u8; size_usize - copy_len];
                        self.memory.store(dest_usize + copy_len, &zeros);
                    }
                }
                //jump opcodes
                JUMP => {
                    let dest = self.stack.pop()?;
                    let dest_usize = dest.as_usize();
                    self.validate_jump_destination(dest_usize)?;
                    self.pc = dest_usize;
                    continue; // Skip the pc increment at the end
                }
                JUMPI => {
                    let dest = self.stack.pop()?;
                    let condition = self.stack.pop()?;
                    if condition != U256::ZERO {
                        let dest_usize = dest.as_usize();
                        self.validate_jump_destination(dest_usize)?;
                        self.pc = dest_usize;
                        continue; // Skip the pc increment at the end
                    }
                }
                POP => {
                    self.stack.pop()?;
                }
                AND => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    self.stack.push(a & b)?;
                }
                OR => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    self.stack.push(a | b)?;
                }
                XOR => {
                    let a = self.stack.pop()?;
                    let b = self.stack.pop()?;
                    self.stack.push(a ^ b)?;
                }
                MLOAD => {
                    let offset = self.stack.pop()?;
                    let offset_usize = offset.as_usize();
                    let bytes_32 = self.memory.load_32bytes(offset_usize);
                    let value = U256::from_be_bytes(bytes_32);
                    self.stack.push(value)?;
                }
                MSTORE => {
                    let offset = self.stack.pop()?;
                    let value = self.stack.pop()?;
                    let offset_usize = offset.as_usize();
                    let bytes_32 = value.to_be_bytes();
                    self.memory.store_32bytes(offset_usize, bytes_32);
                }
                MSIZE => {
                    let size = self.memory.size();
                    self.stack.push(U256::from(size as u128))?;
                }
                JUMPDEST => {
                    // No operation needed for JUMPDEST
                }
                _ => {
                    // @TODO: Implement other opcode implementations
                }
            }

            self.pc += pc_increment; // Move to the next opcode
        }

        Ok(())
    }

    pub fn add(a: u64, b: u64) -> u64 {
        a.wrapping_add(b)
    }

    pub fn sub(a: u64, b: u64) -> u64 {
        a.wrapping_sub(b)
    }

    pub fn mul(a: u64, b: u64) -> u64 {
        a.wrapping_mul(b)
    }

    pub fn div(a: u64, b: u64) -> u64 {
        if b == 0 { 0 } else { a / b }
    }
}
