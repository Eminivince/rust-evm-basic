#[cfg(test)]
mod tests {
    use crate::error::EVMError;
    use crate::evm::EVM;
    use ethnum::U256;

    #[test]
    fn test_evm_initialization() {
        let program = vec![0x60, 0x0a, 0x60, 0x14, 0x01, 0x00];
        let evm = EVM::new(program.clone(), 1000000, 0, vec![]);
        assert_eq!(evm.gas, 1000000);
        assert_eq!(evm.value, 0);
        assert_eq!(evm.program.len(), 6);
        assert!(!evm.stop_flag);
        assert!(!evm.revert_flag);
    }

    #[test]
    fn test_stop() {
        let program = vec![0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert!(evm.stop_flag);
    }

    #[test]
    fn test_push1_and_add() {
        let program = vec![0x60, 0x0a, 0x60, 0x14, 0x01, 0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(30u64));
    }

    #[test]
    fn test_push_multiple_values() {
        let program = vec![
            0x60, 0x01, // PUSH1 1
            0x60, 0x02, // PUSH1 2
            0x60, 0x03, // PUSH1 3
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(3u64));
        assert_eq!(evm.stack.pop().unwrap(), U256::from(2u64));
        assert_eq!(evm.stack.pop().unwrap(), U256::from(1u64));
    }

    #[test]
    fn test_add() {
        let program = vec![0x60, 0x0a, 0x60, 0x14, 0x01, 0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(30u64));
    }

    #[test]
    fn test_sub() {
        let program = vec![0x60, 0x14, 0x60, 0x0a, 0x03, 0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(10u64));
    }

    #[test]
    fn test_mul() {
        let program = vec![0x60, 0x05, 0x60, 0x06, 0x02, 0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(30u64));
    }

    #[test]
    fn test_div() {
        let program = vec![0x60, 0x14, 0x60, 0x05, 0x04, 0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(4u64));
    }

    #[test]
    fn test_div_by_zero() {
        let program = vec![0x60, 0x14, 0x60, 0x00, 0x04, 0x00];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::ZERO);
    }

    #[test]
    fn test_pop() {
        let program = vec![
            0x60, 0x01, // PUSH1 1
            0x60, 0x02, // PUSH1 2
            0x50, // POP
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.size(), 1);
        assert_eq!(evm.stack.pop().unwrap(), U256::from(1u64));
    }

    #[test]
    fn test_and() {
        let program = vec![
            0x60, 0x0f, // PUSH1 0x0f (15)
            0x60, 0x03, // PUSH1 0x03 (3)
            0x16, // AND
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(3u64));
    }

    #[test]
    fn test_or() {
        let program = vec![
            0x60, 0x05, // PUSH1 0x05 (5)
            0x60, 0x03, // PUSH1 0x03 (3)
            0x17, // OR
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(7u64));
    }

    #[test]
    fn test_xor() {
        let program = vec![
            0x60, 0x05, // PUSH1 0x05 (5)
            0x60, 0x03, // PUSH1 0x03 (3)
            0x18, // XOR
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(6u64));
    }

    #[test]
    fn test_eq() {
        let program = vec![
            0x60, 0x05, // PUSH1 5
            0x60, 0x05, // PUSH1 5
            0x14, // EQ
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::ONE);
    }

    #[test]
    fn test_eq_false() {
        let program = vec![
            0x60, 0x05, // PUSH1 5
            0x60, 0x03, // PUSH1 3
            0x14, // EQ
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::ZERO);
    }

    #[test]
    fn test_lt() {
        let program = vec![
            0x60, 0x03, // PUSH1 3
            0x60, 0x05, // PUSH1 5
            0x10, // LT
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::ONE);
    }

    #[test]
    fn test_gt() {
        let program = vec![
            0x60, 0x05, // PUSH1 5
            0x60, 0x03, // PUSH1 3
            0x11, // GT
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::ONE);
    }

    #[test]
    fn test_mstore_and_mload() {
        let program = vec![
            0x60, 0x42, // PUSH1 0x42
            0x60, 0x00, // PUSH1 0x00 (offset)
            0x52, // MSTORE
            0x60, 0x00, // PUSH1 0x00 (offset)
            0x51, // MLOAD
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        let loaded = evm.stack.pop().unwrap();
        assert_eq!(loaded, U256::from(0x42u64));
    }

    #[test]
    fn test_msize() {
        let program = vec![
            0x60, 0x42, // PUSH1 0x42
            0x60, 0x00, // PUSH1 0x00
            0x52, // MSTORE (stores 32 bytes)
            0x59, // MSIZE
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        let size = evm.stack.pop().unwrap();
        assert_eq!(size, U256::from(32u64));
    }

    #[test]
    fn test_sstore_and_sload() {
        let program = vec![
            0x60, 0x64, // PUSH1 100
            0x60, 0x01, // PUSH1 1 (key)
            0x55, // SSTORE
            0x60, 0x01, // PUSH1 1 (key)
            0x54, // SLOAD
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 25000, 0, vec![]);
        assert!(evm.run().is_ok());
        let value = evm.stack.pop().unwrap();
        assert_eq!(value, U256::from(100u64));
    }

    #[test]
    fn test_calldatasize() {
        let calldata = vec![0x01, 0x02, 0x03, 0x04];
        let program = vec![0x36, 0x00];
        let mut evm = EVM::new(program, 1000, 0, calldata.clone());
        assert!(evm.run().is_ok());
        let size = evm.stack.pop().unwrap();
        assert_eq!(size, U256::from(calldata.len() as u64));
    }

    #[test]
    fn test_calldataload() {
        let calldata = vec![0x01, 0x02, 0x03, 0x04, 0x05];
        let program = vec![
            0x60, 0x00, // PUSH1 0 (offset)
            0x35, // CALLDATALOAD
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, calldata);
        assert!(evm.run().is_ok());
        let loaded = evm.stack.pop().unwrap();
        assert!(loaded > U256::ZERO);
    }

    #[test]
    fn test_return() {
        let program = vec![
            0x60, 0x04, // PUSH1 4 (size)
            0x60, 0x00, // PUSH1 0 (offset)
            0xf3, // RETURN
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert!(evm.stop_flag);
    }

    #[test]
    fn test_revert() {
        let program = vec![
            0x60, 0x04, // PUSH1 4 (size)
            0x60, 0x00, // PUSH1 0 (offset)
            0xfd, // REVERT
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert!(evm.revert_flag);
    }

    #[test]
    fn test_jump_valid() {
        let program = vec![
            0x60, 0x06, // PUSH1 6 (destination - JUMPDEST is at index 6)
            0x56, // JUMP
            0x00, // STOP (should not reach)
            0x00, // STOP
            0x00, // STOP
            0x5b, // JUMPDEST (at index 6)
            0x60, 0x42, // PUSH1 0x42
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(0x42u64));
    }

    #[test]
    fn test_jump_invalid_destination() {
        let program = vec![
            0x60, 0x03, // PUSH1 3 (invalid destination)
            0x56, // JUMP
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(matches!(evm.run(), Err(EVMError::InvalidJumpDestination)));
    }

    #[test]
    fn test_jumpi_true() {
        let program = vec![
            0x60, 0x01, // PUSH1 1 (condition)
            0x60, 0x08, // PUSH1 8 (destination - JUMPDEST is at index 8)
            0x57, // JUMPI
            0x60, 0x00, // PUSH1 0 (should not reach)
            0x00, // STOP
            0x5b, // JUMPDEST (at index 8)
            0x60, 0x42, // PUSH1 0x42
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(0x42u64));
    }

    #[test]
    fn test_jumpi_false() {
        let program = vec![
            0x60, 0x00, // PUSH1 0 (condition)
            0x60, 0x06, // PUSH1 6 (destination)
            0x57, // JUMPI
            0x60, 0x42, // PUSH1 0x42 (should reach)
            0x00, // STOP
            0x5b, // JUMPDEST
            0x60, 0x00, // PUSH1 0
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(0x42u64));
    }

    #[test]
    fn test_stack_underflow() {
        let program = vec![0x01]; // ADD without enough stack items
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(matches!(evm.run(), Err(EVMError::StackUnderflow)));
    }

    #[test]
    fn test_complex_arithmetic() {
        let program = vec![
            0x60, 0x0a, // PUSH1 10
            0x60, 0x14, // PUSH1 20
            0x01, // ADD (30)
            0x60, 0x05, // PUSH1 5
            0x02, // MUL (150)
            0x60, 0x0a, // PUSH1 10
            0x04, // DIV (15)
            0x00, // STOP
        ];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert_eq!(evm.stack.pop().unwrap(), U256::from(15u64));
    }

    #[test]
    fn test_push32() {
        let mut program = vec![0x7f];
        program.extend_from_slice(&[0x42u8; 32]);
        program.push(0x00);
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        let value = evm.stack.pop().unwrap();
        assert!(value > U256::ZERO);
    }
}
