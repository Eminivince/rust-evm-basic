use ethnum::U256;
use mini_evm::evm::EVM;

fn main() {
    // Simple program to test the EVM: PUSH1 10, PUSH1 20, ADD, STOP
    let program = vec![0x60, 0x0a, 0x60, 0x14, 0x01, 0x00];
    let mut evm = EVM::new(program, 1000000, 0, vec![]);

    match evm.run() {
        Ok(()) => {
            println!("✓ EVM execution completed successfully");
            println!("Stop flag: {}", evm.stop_flag);
            println!("Revert flag: {}", evm.revert_flag);

            // Check if we have a result on the stack
            if let Ok(result) = evm.stack.pop() {
                println!("Stack result: {}", result);
            }

            if !evm.return_data.is_empty() {
                println!("Return data: {:?}", evm.return_data);
            }

            if !evm.logs.is_empty() {
                println!("Logs: {:?}", evm.logs);
            }
        }
        Err(e) => {
            eprintln!("EVM error: {}", e);
            std::process::exit(1);
        }
    }

    //Test the EVM with a more complex program
    let program = vec![
        0x60, 0x0a, // PUSH1 10
        0x60, 0x14, // PUSH1 20
        0x01, // ADD
        0x60, 0x05, // PUSH1 5
        0x02, // MUL
        0x60, 0x0a, // PUSH1 10
        0x04, // DIV
        0x00, // STOP
    ];
    let mut evm = EVM::new(program, 1000000, 0, vec![]);
    match evm.run() {
        Ok(()) => {
            println!("✓ EVM execution completed successfully");
            println!("Stop flag: {}", evm.stop_flag);
            println!("Revert flag: {}", evm.revert_flag);
            assert_eq!(evm.stack.pop().unwrap(), U256::from(15u64));
        }
        Err(e) => {
            eprintln!("✗ EVM error: {}", e);
            std::process::exit(1);
        }
    }
}
