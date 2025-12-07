use crate::evm;
use crate::memory;
use crate::stack;
use crate::storage;

mod tests {
    use super::stack::Stack;
    #[test]
    fn test_stack_operations() {
        use ethnum::U256;
        let mut stack: Stack<U256> = Stack::new();
        assert!(stack.is_empty());
        stack.push(U256::from(1u64)).unwrap();
        stack.push(U256::from(2u64)).unwrap();
        stack.push(U256::from(3u64)).unwrap();
        assert_eq!(stack.size(), 3);
        assert_eq!(stack.peek(), Some(&U256::from(3u64)));
        stack.pop().unwrap();
        assert_eq!(stack.size(), 2);
        assert_eq!(stack.peek(), Some(&U256::from(2u64)));
        stack.clear();
        assert!(stack.is_empty());
    }
    #[test]
    fn test_get_all() {
        use ethnum::U256;
        let mut stack: Stack<U256> = Stack::new();
        stack.push(U256::from(1u64)).unwrap();
        stack.push(U256::from(2u64)).unwrap();
        stack.push(U256::from(3u64)).unwrap();
        let all_elements = stack.get_all();
        assert_eq!(all_elements.len(), 3);
    }
}

// tests for the Memory struct#[cfg(test)]
mod memory_tests {
    use super::memory::Memory;
    #[test]
    fn test_memory_operations() {
        let mut memory = Memory::new();
        memory.store(0, &[1, 2, 3, 4]).unwrap();
        assert_eq!(memory.access(0, 4).unwrap(), &[1, 2, 3, 4]);
        memory.store(10, &[5, 6, 7, 8]).unwrap();
        assert_eq!(memory.access(10, 4).unwrap(), &[5, 6, 7, 8]);
        let bytes_32 = memory.load_32bytes(0).unwrap();
        assert_eq!(&bytes_32[0..4], &[1, 2, 3, 4]);
    }
}

// tests for the Storage struct#[cfg(test)]
mod storage_tests {
    use super::storage::Storage;
    use ethnum::U256;
    #[test]
    fn test_storage_operations() {
        let mut storage = Storage::new();
        storage.store(U256::from(1u64), U256::from(100u64));
        storage.store(U256::from(2u64), U256::from(200u64));

        let (is_warm_1, value_1) = storage.load(U256::from(1u64));
        assert_eq!(is_warm_1, false);
        assert_eq!(value_1, U256::from(100u64));
        let (is_warm_1_again, value_1_again) = storage.load(U256::from(1u64));
        assert_eq!(is_warm_1_again, true);
        assert_eq!(value_1_again, U256::from(100u64));
        let (is_warm_2, value_2) = storage.load(U256::from(2u64));
        assert_eq!(is_warm_2, false);
        assert_eq!(value_2, U256::from(200u64));
        let (is_warm_3, value_3) = storage.load(U256::from(3u64));
        assert_eq!(is_warm_3, false);
        assert_eq!(value_3, U256::ZERO);
    }
}

// tests for the EVM struct#[cfg(test)] add, mul, sub
mod evm_tests {
    use super::evm::EVM;
    #[test]
    fn test_evm_initialization() {
        let program = vec![0x60, 0x0a, 0x60, 0x14, 0x01]; // PUSH1 0x0a, PUSH1 0x14, ADD
        let mut evm = EVM::new(program, 1000000, 0, vec![]);
        assert_eq!(evm.gas, 1000000);
        assert_eq!(evm.value, 0);
        assert_eq!(evm.program.len(), 5);
    }
    #[test]
    fn test_gas_decrease() {
        let program = vec![];
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.gas_decrease(500).is_ok());
        assert_eq!(evm.gas, 500);
        assert!(evm.gas_decrease(600).is_err());
    }

    //Test run method
    #[test]
    fn test_run_method() {
        let program = vec![0x00]; // STOP opcode
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert!(evm.stop_flag);
    }

    //Test run method with ADD opcode
    #[test]
    fn test_run_add_opcode() {
        use ethnum::U256;
        let program = vec![0x60, 0x0a, 0x60, 0x14, 0x01, 0x00]; // PUSH1 0x0a, PUSH1 0x14, ADD, STOP
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert!(evm.stop_flag);
        assert_eq!(evm.stack.pop().unwrap(), U256::from(30u64)); // 10 + 20 = 30
    }

    //Test run method with SUB opcode
    #[test]
    fn test_run_sub_opcode() {
        use ethnum::U256;
        let program = vec![0x60, 0x14, 0x60, 0x0a, 0x03, 0x00]; // PUSH1 0x14, PUSH1 0x0a, SUB, STOP
        let mut evm = EVM::new(program, 1000, 0, vec![]);
        assert!(evm.run().is_ok());
        assert!(evm.stop_flag);
        assert_eq!(evm.stack.pop().unwrap(), U256::from(10u64)); // 20 - 10 = 10
    }
}
