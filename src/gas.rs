pub const GAS_ZERO: u64 = 0;
pub const GAS_BASE: u64 = 2;
pub const GAS_VERYLOW: u64 = 3;
pub const GAS_LOW: u64 = 5;
pub const GAS_MID: u64 = 8;
pub const GAS_HIGH: u64 = 10;
pub const GAS_JUMPDEST: u64 = 1;
pub const GAS_SLOAD: u64 = 2100;
pub const GAS_SSTORE: u64 = 20000;
pub const GAS_MEMORY: u64 = 3;
pub const GAS_MEMORY_QUADRATIC_DIVISOR: u64 = 512;
pub const GAS_COPY: u64 = 3;
pub const GAS_LOG: u64 = 375;
pub const GAS_LOG_TOPIC: u64 = 375;
pub const GAS_LOG_DATA: u64 = 8;
pub const GAS_CALL: u64 = 700;
pub const GAS_STIPEND_CALL: u64 = 2300;
pub const GAS_SELFDESTRUCT: u64 = 5000;

pub fn memory_gas_cost(size: usize) -> u64 {
    let size_words = (size + 31) / 32;
    (size_words * size_words) as u64 / GAS_MEMORY_QUADRATIC_DIVISOR
        + (size_words as u64) * GAS_MEMORY
}
