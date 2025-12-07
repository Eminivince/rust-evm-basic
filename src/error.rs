#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EVMError {
    StackUnderflow,
    StackOverflow,
    InvalidJumpDestination,
    OutOfGas,
    InvalidMemoryAccess,
    UnknownOpcode(u8),
    Revert(Vec<u8>),
    InvalidValue(u128),
}

impl std::fmt::Display for EVMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EVMError::StackUnderflow => write!(f, "Stack underflow"),
            EVMError::StackOverflow => write!(f, "Stack overflow"),
            EVMError::InvalidJumpDestination => write!(f, "Invalid jump destination"),
            EVMError::OutOfGas => write!(f, "Out of gas"),
            EVMError::InvalidMemoryAccess => write!(f, "Invalid memory access"),
            EVMError::UnknownOpcode(op) => write!(f, "Unknown opcode: 0x{:02x}", op),
            EVMError::Revert(data) => write!(f, "Revert: {:?}", data),
            EVMError::InvalidValue(val) => write!(f, "Invalid value: {} (exceeds usize::MAX)", val),
        }
    }
}

impl std::error::Error for EVMError {}
