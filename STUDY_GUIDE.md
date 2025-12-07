# EVM Implementation Study Guide

## Table of Contents

1. [Introduction](#introduction)
2. [Getting Started: Where to Begin](#getting-started-where-to-begin)
3. [Understanding the Architecture](#understanding-the-architecture)
4. [Module-by-Module Walkthrough](#module-by-module-walkthrough)
5. [How Everything Fits Together](#how-everything-fits-together)
6. [Reading Path: Recommended Order](#reading-path-recommended-order)
7. [Deep Dives: Key Concepts](#deep-dives-key-concepts)
8. [Practical Examples](#practical-examples)
9. [Exercises and Challenges](#exercises-and-challenges)

---

## Introduction

### What is This Codebase?

This is a **simplified but correct** implementation of the Ethereum Virtual Machine (EVM) in Rust. It's designed to be:

- **Educational**: Easy to understand EVM internals
- **Correct**: Implements core EVM mechanics properly
- **Modular**: Clean separation of concerns
- **Tested**: Comprehensive test coverage

### What You'll Learn

By studying this codebase, you'll understand:

- How EVM bytecode execution works
- Stack-based virtual machine architecture
- Memory and storage management
- Gas accounting and metering
- Opcode dispatch and execution
- Error handling in execution environments

---

## Getting Started: Where to Begin

### Prerequisites

- Basic Rust knowledge (structs, enums, traits, `Result` types)
- Understanding of stack data structures (LIFO)
- Familiarity with hexadecimal notation (0x60, 0x01, etc.)

### Quick Start Path (1 hour)

1. **Start here**: `src/main.rs` - See a complete example
2. **Then**: `src/evm.rs` lines 9-40 - Understand the EVM struct
3. **Next**: `src/stack.rs` - Learn the fundamental data structure
4. **Finally**: `src/evm.rs` lines 107-169 - See execution in action

### Deep Dive Path (Full understanding)

Follow the [Reading Path](#reading-path-recommended-order) section below for a comprehensive walkthrough.

---

## Understanding the Architecture

### High-Level Overview

```
┌─────────────────────────────────────────────────────────┐
│                        EVM Struct                        │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐ │
│  │  Stack   │  │  Memory  │  │ Storage  │  │  Gas   │ │
│  │ (LIFO)   │  │ (Byte[]) │  │(HashMap) │  │ (u64)  │ │
│  └──────────┘  └──────────┘  └──────────┘  └────────┘ │
│                                                         │
│  Program Counter (pc) → Program Bytecode → Opcodes     │
└─────────────────────────────────────────────────────────┘
```

### Core Components

1. **Stack** (`src/stack.rs`): LIFO data structure for 256-bit values
2. **Memory** (`src/memory.rs`): Byte-addressable, dynamically expanding memory
3. **Storage** (`src/storage.rs`): Persistent key-value store (256-bit keys/values)
4. **Gas** (`src/gas.rs`): Gas cost constants and calculation functions
5. **Error Handling** (`src/error.rs`): Custom error types for execution failures
6. **EVM** (`src/evm.rs`): Main execution engine that orchestrates everything

### Execution Flow

```
1. Create EVM instance with bytecode
2. Enter execution loop (run())
3. Fetch opcode at program counter (pc)
4. Dispatch to opcode handler
5. Execute opcode (modify stack/memory/storage)
6. Decrement gas
7. Increment program counter
8. Repeat until STOP or error
```

---

## Module-by-Module Walkthrough

### 1. `src/error.rs` - Error Handling

**Purpose**: Define all possible execution errors

**Key Concepts**:

- Custom error enum `EVMError` with variants for different failure modes
- Implements `Display` trait for user-friendly error messages
- All errors are recoverable (no panics)

**Read this file**: Start here! It's short and shows what can go wrong.

**Important Types**:

```rust
pub enum EVMError {
    StackUnderflow,        // Tried to pop from empty stack
    StackOverflow,         // Exceeded 1024 item limit
    InvalidJumpDestination,// JUMP to non-JUMPDEST
    OutOfGas,              // Gas exhausted
    InvalidMemoryAccess,   // Out of bounds memory access
    UnknownOpcode(u8),     // Unrecognized opcode byte
    Revert(Vec<u8>),       // Contract reverted
    InvalidValue(u128),    // Value exceeds usize::MAX
}
```

**Why it matters**: Every operation returns `Result<T, EVMError>`, making the code safe and predictable.

---

### 2. `src/stack.rs` - The EVM Stack

**Purpose**: Implement LIFO stack for 256-bit values

**Key Concepts**:

- Maximum size: 1024 items (EVM specification)
- Operations: push, pop, peek (all return `Result`)
- Generic type `T` but always used with `U256` in practice

**Read this file**: Essential foundation - stack is central to EVM.

**Important Methods**:

```rust
push(item: T) -> Result<(), EVMError>   // Add item to top
pop() -> Result<T, EVMError>            // Remove and return top item
peek() -> Option<&T>                    // View top without removing
```

**Stack Behavior**:

- Last In, First Out (LIFO)
- When ADD pops: `a = pop()` (top), `b = pop()` (second)
- Result is `b + a` (second + top)

**Example**:

```rust
// Stack state: [10, 20]  (20 is on top)
// After ADD:
//   1. pop() = 20 (a)
//   2. pop() = 10 (b)
//   3. push(10 + 20) = 30
// Final: [30]
```

---

### 3. `src/memory.rs` - EVM Memory

**Purpose**: Byte-addressable, dynamically expanding memory

**Key Concepts**:

- Memory starts empty and expands as needed
- Maximum size: 1GB (1024 _ 1024 _ 1024 bytes)
- Automatic zero-padding when expanding
- Word-aligned operations (32 bytes for MLOAD/MSTORE)

**Read this file**: Important for understanding how contracts handle data.

**Important Methods**:

```rust
access(offset: usize, size: usize) -> Result<&[u8], EVMError>
load_32bytes(offset: usize) -> Result<[u8; 32], EVMError>
store_32bytes(offset: usize, value: [u8; 32]) -> Result<(), EVMError>
```

**Memory Behavior**:

- Initially empty (size = 0)
- Reading beyond current size returns zeros (after expansion)
- Writing expands memory automatically
- All operations check bounds against MAX_MEMORY_SIZE

**Example**:

```rust
let mut mem = Memory::new();
mem.store_32bytes(0, value)?;        // Expands to 32 bytes
mem.store_32bytes(64, value)?;       // Expands to 96 bytes (padding 32-64)
let data = mem.load_32bytes(32)?;    // Returns 32 zeros (padding)
```

---

### 4. `src/storage.rs` - EVM Storage

**Purpose**: Persistent key-value storage (contract state)

**Key Concepts**:

- 256-bit keys and values
- Persistent across transactions (unlike memory)
- Warm/cold access tracking (for gas optimization)
- Simple cache implementation (1024 entry limit)

**Read this file**: Understand contract state management.

**Important Methods**:

```rust
store(key: U256, value: U256)        // Write to storage
load(key: U256) -> (bool, U256)      // Read from storage
                                         // Returns: (is_warm, value)
```

**Storage Behavior**:

- First access is "cold" (expensive)
- Subsequent accesses are "warm" (cheaper)
- Cache tracks warm keys (simplified implementation)
- Missing keys return `U256::ZERO`

**Example**:

```rust
storage.store(key, 100)?;
let (is_warm1, val1) = storage.load(key);  // (false, 100) - cold
let (is_warm2, val2) = storage.load(key);  // (true, 100)  - warm
```

---

### 5. `src/gas.rs` - Gas Accounting

**Purpose**: Define gas costs and calculation functions

**Key Concepts**:

- Gas is the execution fee unit
- Different opcodes cost different amounts
- Memory expansion has quadratic cost
- Storage operations are expensive

**Read this file**: Understand how execution costs are calculated.

**Important Constants**:

```rust
GAS_VERYLOW: 3      // ADD, SUB, PUSH
GAS_LOW: 5          // MUL, DIV
GAS_SLOAD: 2100     // Storage read
GAS_SSTORE: 20000   // Storage write
```

**Gas Calculation**:

- Memory cost: Quadratic formula (words² / 512 + words \* 3)
- Copy operations: 3 gas per 32-byte word
- Gas is deducted before opcode execution

---

### 6. `src/constants.rs` - Opcode Enum

**Purpose**: Define all opcode types

**Key Concepts**:

- Enum of all supported opcodes
- Used for type-safe opcode dispatch
- Not all opcodes in enum are implemented

**Read this file**: Quick reference for opcode names.

**Note**: The actual byte values are in `evm.rs` match statement, not here.

---

### 7. `src/evm.rs` - The Execution Engine

**Purpose**: Main EVM implementation - orchestrates everything

**Key Concepts**:

- Program counter (pc) tracks execution position
- Opcode dispatch via match statements
- Execution loop until STOP or error
- Coordinates stack, memory, storage, gas

**Read this file**: This is the heart of the EVM - read it thoroughly!

**Structure Overview**:

#### EVM Struct (lines 9-22)

```rust
pub struct EVM {
    pub stack: Stack<U256>,      // Operand stack
    pub memory: Memory,           // Working memory
    pub storage: Storage,         // Persistent storage
    pub pc: usize,                // Program counter
    pub gas: u64,                 // Remaining gas
    pub stop_flag: bool,          // Execution stopped?
    pub revert_flag: bool,        // Execution reverted?
    pub return_data: Vec<u8>,     // RETURN data
    pub logs: Vec<(U256, Vec<u8>)>, // Event logs
    pub value: u128,              // ETH value sent
    pub program: Vec<u8>,         // Bytecode to execute
    pub calldata: Vec<u8>,        // Function call data
}
```

#### Execution Loop (lines 107-458)

**Phase 1: Opcode Fetch** (lines 108-156)

- Check if should continue (`should_execute_next_opcode()`)
- Read byte at program counter
- Match byte to opcode enum

**Phase 2: Opcode Dispatch** (lines 158-451)

- Match opcode enum to handler
- Execute opcode logic
- Handle errors with `?` operator

**Phase 3: State Update** (line 454)

- Increment program counter
- Loop continues

#### Key Helper Functions

**`u256_to_usize_safe()`** (lines 79-85)

- Safely converts U256 to usize
- Returns error if value > usize::MAX
- Critical for memory/storage offsets

**`validate_jump_destination()`** (lines 68-77)

- Ensures jump target is valid
- Must be within program bounds
- Must point to JUMPDEST opcode (0x5b)

**`push_bytes()`** (lines 87-105)

- Handles PUSH1 through PUSH32
- Reads variable number of bytes
- Converts to U256 and pushes to stack

---

## How Everything Fits Together

### Execution Example: Simple Addition

Let's trace through: `PUSH1 10, PUSH1 20, ADD, STOP`

```
Bytecode: [0x60, 0x0a, 0x60, 0x14, 0x01, 0x00]
           └─PUSH1┘ └─10─┘ └─PUSH1┘ └─20─┘ └ADD┘ └STOP┘
```

**Step-by-Step Execution**:

1. **Initialization**

   ```
   pc = 0, stack = [], gas = 1000000
   ```

2. **PUSH1 10** (pc = 0)

   ```
   - Read opcode: 0x60 (PUSH1)
   - Read data byte: 0x0a (10)
   - Push 10 to stack
   - pc = 2, stack = [10]
   ```

3. **PUSH1 20** (pc = 2)

   ```
   - Read opcode: 0x60 (PUSH1)
   - Read data byte: 0x14 (20)
   - Push 20 to stack
   - pc = 4, stack = [10, 20]
   ```

4. **ADD** (pc = 4)

   ```
   - Read opcode: 0x01 (ADD)
   - Pop stack: a = 20 (top)
   - Pop stack: b = 10 (second)
   - Calculate: result = 10 + 20 = 30
   - Push 30 to stack
   - pc = 5, stack = [30]
   ```

5. **STOP** (pc = 5)
   ```
   - Read opcode: 0x00 (STOP)
   - Set stop_flag = true
   - Exit execution loop
   ```

### Component Interactions

```
┌─────────────────────────────────────────────────────────────┐
│                    Opcode Execution                          │
└─────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          │                   │                   │
          ▼                   ▼                   ▼
    ┌──────────┐       ┌──────────┐       ┌──────────┐
    │   Stack  │       │  Memory  │       │ Storage  │
    │  Pop/Push│       │ Load/Store│      │ Load/Store│
    └──────────┘       └──────────┘       └──────────┘
          │                   │                   │
          └───────────────────┼───────────────────┘
                              │
                              ▼
                        ┌──────────┐
                        │   Gas    │
                        │ Decrement│
                        └──────────┘
```

**Example: MLOAD Opcode**

```rust
MLOAD => {
    // 1. Decrement gas
    self.gas_decrease(gas::GAS_VERYLOW)?;

    // 2. Get offset from stack
    let offset = self.stack.pop()?;
    let offset_usize = self.u256_to_usize_safe(offset)?;

    // 3. Calculate memory expansion cost
    let new_size = offset_usize + 32;
    if new_size > self.memory.size() {
        let gas_cost = gas::memory_gas_cost(new_size)
                     - gas::memory_gas_cost(self.memory.size());
        self.gas_decrease(gas_cost)?;
    }

    // 4. Read from memory (expands if needed)
    let bytes_32 = self.memory.load_32bytes(offset_usize)?;

    // 5. Convert to U256 and push to stack
    let value = U256::from_be_bytes(bytes_32);
    self.stack.push(value)?;
}
```

---

## Reading Path: Recommended Order

### Path 1: Quick Understanding (2-3 hours)

**Goal**: Understand how EVM execution works

1. **Start**: `src/main.rs`

   - See complete working example
   - Understand basic usage

2. **Next**: `src/error.rs` (5 min)

   - What can go wrong
   - Error types used throughout

3. **Then**: `src/stack.rs` (15 min)

   - Fundamental data structure
   - LIFO operations

4. **Core**: `src/evm.rs` lines 9-105 (30 min)

   - EVM struct definition
   - Helper functions
   - Key concepts

5. **Execution**: `src/evm.rs` lines 107-169 (30 min)

   - Execution loop
   - STOP and ADD opcodes
   - Understand the flow

6. **Explore**: `src/evm.rs` lines 170-263 (30 min)

   - More opcodes (SUB, MUL, DIV, etc.)
   - See patterns

7. **Memory**: `src/memory.rs` (20 min)

   - How memory works
   - MLOAD/MSTORE opcodes in evm.rs

8. **Storage**: `src/storage.rs` (15 min)

   - Persistent storage
   - SLOAD/SSTORE opcodes in evm.rs

9. **Tests**: `src/evm_tests.rs` (30 min)
   - See examples
   - Understand expected behavior

### Path 2: Complete Understanding (1-2 days)

**Goal**: Deep understanding of all components

1. **Foundation** (3 hours)

   - `src/error.rs` - Error handling philosophy
   - `src/stack.rs` - Stack implementation details
   - `src/gas.rs` - Gas accounting system
   - `src/constants.rs` - Opcode definitions

2. **Core Components** (4 hours)

   - `src/memory.rs` - Memory management
   - `src/storage.rs` - Storage system
   - Read tests in `src/test.rs`

3. **Execution Engine** (6 hours)

   - `src/evm.rs` line by line
   - Understand each opcode
   - Trace execution flow
   - Study helper functions

4. **Integration** (2 hours)

   - `src/main.rs` - Complete examples
   - `src/evm_tests.rs` - Test cases
   - Write your own test

5. **Deep Dive** (3 hours)
   - Jump validation logic
   - PUSH opcode handling
   - Memory expansion calculations
   - Error propagation

### Path 3: Implementer's Path (For adding features)

**Goal**: Understand enough to add new opcodes

1. Study existing opcode implementations
2. Understand gas accounting patterns
3. Learn error handling with `Result`
4. Study stack operand order
5. Implement a simple opcode (e.g., MOD)
6. Write tests for it

---

## Deep Dives: Key Concepts

### 1. Stack Operand Order (Critical!)

**EVM Stack is LIFO (Last In, First Out)**

When you pop values, you get them in reverse order:

```rust
// Stack state: [10, 20, 30]
//                ↑  ↑  ↑
//              bottom top

let a = stack.pop()?;  // a = 30 (top)
let b = stack.pop()?;  // b = 20 (second)
let c = stack.pop()?;  // c = 10 (bottom)
```

**For Binary Operations (ADD, SUB, etc.)**:

```rust
// Stack: [10, 20]
// After ADD:
let a = stack.pop()?;  // a = 20 (second operand)
let b = stack.pop()?;  // b = 10 (first operand)
let result = b + a;    // 10 + 20 = 30
stack.push(result)?;
```

**Why this matters**: The EVM specification says operands come in this order. Our implementation follows it correctly.

**Example from code** (ADD opcode):

```rust
ADD => {
    let a = self.stack.pop()?;  // Top element (second value)
    let b = self.stack.pop()?;  // Second element (first value)
    let result = b.wrapping_add(a);  // First + Second
    self.stack.push(result)?;
}
```

### 2. Program Counter (PC) Management

**PC tracks current execution position in bytecode**

```rust
pub pc: usize,  // Index into program Vec<u8>
```

**Normal Increment**:

- Most opcodes: `pc += 1` (move to next byte)

**Special Cases**:

- **PUSH opcodes**: `pc += 1 + data_bytes`
  - PUSH1: pc += 2 (opcode + 1 data byte)
  - PUSH32: pc += 33 (opcode + 32 data bytes)
- **JUMP/JUMPI**: `pc = destination` (jump to new location)
  - Must point to JUMPDEST opcode

**Example**:

```rust
// Bytecode: [0x60, 0x0a, 0x60, 0x14, 0x01]
//            pc=0  pc=1   pc=2  pc=3   pc=4

// At pc=0: PUSH1 reads 0x0a, then pc becomes 2
// At pc=2: PUSH1 reads 0x14, then pc becomes 4
// At pc=4: ADD executes, then pc becomes 5
```

### 3. Gas Accounting

**Every operation costs gas**

```rust
pub fn gas_decrease(&mut self, amount: u64) -> Result<(), EVMError> {
    self.gas = self.gas.checked_sub(amount)
        .ok_or(EVMError::OutOfGas)?;
    Ok(())
}
```

**Gas is deducted BEFORE execution**:

- If opcode fails, gas is still spent
- Prevents gas exhaustion attacks

**Memory Expansion Cost**:

- Quadratic formula: `(words² / 512) + (words * 3)`
- Only pay for NEW memory (difference)
- Example: Expanding 0→32 bytes costs 3 gas
- Expanding 32→64 bytes costs 6 gas (3 new + 3)

### 4. Memory Expansion

**Memory grows automatically as needed**

```rust
pub fn load_32bytes(&mut self, offset: usize) -> Result<[u8; 32], EVMError> {
    // Check max size first
    if offset.saturating_add(32) > Self::MAX_MEMORY_SIZE {
        return Err(EVMError::InvalidMemoryAccess);
    }

    // Expand if needed (with zeros)
    if offset + 32 > self.data.len() {
        self.data.resize(offset + 32, 0);
    }

    // Read 32 bytes
    let mut result = [0u8; 32];
    result.copy_from_slice(&self.data[offset..offset + 32]);
    Ok(result)
}
```

**Key Points**:

- Reading beyond current size is valid (returns zeros)
- Memory never shrinks (only expands)
- All gaps are zero-padded

### 5. Jump Validation

**Jumps must land on JUMPDEST opcode**

```rust
fn validate_jump_destination(&self, dest: U256) -> Result<usize, EVMError> {
    // 1. Convert safely
    let dest_usize = self.u256_to_usize_safe(dest)?;

    // 2. Check bounds
    if dest_usize >= self.program.len() {
        return Err(EVMError::InvalidJumpDestination);
    }

    // 3. Must be JUMPDEST (0x5b)
    if self.program[dest_usize] != 0x5b {
        return Err(EVMError::InvalidJumpDestination);
    }

    Ok(dest_usize)
}
```

**Why this matters**:

- Prevents jumping into middle of opcodes
- JUMPDEST marks valid jump targets
- Critical for security

### 6. Safe Type Conversions

**U256 → usize conversion can fail**

```rust
fn u256_to_usize_safe(&self, val: U256) -> Result<usize, EVMError> {
    if val > U256::from(usize::MAX as u128) {
        return Err(EVMError::InvalidValue(val.as_u128()));
    }
    Ok(val.as_usize())
}
```

**Why needed**:

- U256 can hold values up to 2^256 - 1
- usize is platform-dependent (32 or 64 bit)
- Memory offsets must fit in usize
- Must check before conversion

---

## Practical Examples

### Example 1: Simple Arithmetic

**Bytecode**: `PUSH1 10, PUSH1 20, ADD, STOP`

```rust
let program = vec![
    0x60, 0x0a,  // PUSH1 10
    0x60, 0x14,  // PUSH1 20
    0x01,        // ADD
    0x00,        // STOP
];

let mut evm = EVM::new(program, 1000, 0, vec![]);
evm.run()?;

// Stack now contains: [30]
let result = evm.stack.pop()?;
assert_eq!(result, U256::from(30u64));
```

**Trace**:

1. Push 10 → stack = [10]
2. Push 20 → stack = [10, 20]
3. ADD pops 20, then 10, adds → stack = [30]
4. STOP → execution ends

### Example 2: Memory Operations

**Bytecode**: `PUSH1 0x42, PUSH1 0, MSTORE, PUSH1 0, MLOAD, STOP`

```rust
let program = vec![
    0x60, 0x42,  // PUSH1 0x42 (value)
    0x60, 0x00,  // PUSH1 0 (offset)
    0x52,        // MSTORE (store 0x42 at offset 0)
    0x60, 0x00,  // PUSH1 0 (offset)
    0x51,        // MLOAD (load from offset 0)
    0x00,        // STOP
];

let mut evm = EVM::new(program, 1000, 0, vec![]);
evm.run()?;

// Stack now contains: [0x42...000] (32-byte value)
let result = evm.stack.pop()?;
// Result is 0x4200...00 (0x42 in first byte, rest zeros)
```

**Trace**:

1. Push 0x42 → stack = [0x42]
2. Push 0 → stack = [0x42, 0]
3. MSTORE: Store 0x42 at memory[0-31] → stack = []
4. Push 0 → stack = [0]
5. MLOAD: Load from memory[0-31] → stack = [0x42...00]
6. STOP

### Example 3: Storage Operations

**Bytecode**: `PUSH1 100, PUSH1 1, SSTORE, PUSH1 1, SLOAD, STOP`

```rust
let program = vec![
    0x60, 0x64,  // PUSH1 100 (value)
    0x60, 0x01,  // PUSH1 1 (key)
    0x55,        // SSTORE
    0x60, 0x01,  // PUSH1 1 (key)
    0x54,        // SLOAD
    0x00,        // STOP
];

let mut evm = EVM::new(program, 25000, 0, vec![]); // Need more gas for SSTORE
evm.run()?;

// Stack now contains: [100]
let result = evm.stack.pop()?;
assert_eq!(result, U256::from(100u64));
```

**Trace**:

1. Push 100 → stack = [100]
2. Push 1 → stack = [100, 1]
3. SSTORE: storage[1] = 100 → stack = []
4. Push 1 → stack = [1]
5. SLOAD: Load storage[1] → stack = [100]
6. STOP

### Example 4: Conditional Jump

**Bytecode**: `PUSH1 1, PUSH1 6, JUMPI, PUSH1 99, STOP, JUMPDEST, PUSH1 42, STOP`

```rust
let program = vec![
    0x60, 0x01,  // PUSH1 1 (condition - true)
    0x60, 0x06,  // PUSH1 6 (jump destination)
    0x57,        // JUMPI (jump if condition != 0)
    0x60, 0x63,  // PUSH1 99 (should be skipped)
    0x00,        // STOP (should be skipped)
    0x5b,        // JUMPDEST (at index 6)
    0x60, 0x2a,  // PUSH1 42
    0x00,        // STOP
];

let mut evm = EVM::new(program, 1000, 0, vec![]);
evm.run()?;

// Stack contains: [42] (jumped, skipped 99)
let result = evm.stack.pop()?;
assert_eq!(result, U256::from(42u64));
```

**Trace**:

1. Push 1 → stack = [1]
2. Push 6 → stack = [1, 6]
3. JUMPI: condition=1 (true), jump to pc=6 → pc = 6
4. (Skip bytes 4-5)
5. JUMPDEST at pc=6 → no op
6. Push 42 → stack = [42]
7. STOP

---


## Common Questions
## File Reference Guide

### Core Files (Read First)

- `src/lib.rs`: Module declarations
- `src/error.rs`: Error types (short, read first)
- `src/stack.rs`: Stack implementation (foundation)
- `src/evm.rs`: Main EVM engine (most important)

### Supporting Files

- `src/memory.rs`: Memory implementation
- `src/storage.rs`: Storage implementation
- `src/gas.rs`: Gas constants and functions
- `src/constants.rs`: Opcode enum definitions

### Example Files

- `src/main.rs`: Usage examples
- `src/evm_tests.rs`: Comprehensive test suite
- `src/test.rs`: Unit tests for components

### Documentation

- `README.md`: Project overview and features
- `STUDY_GUIDE.md`: This file!

---

## File Reference Guide

### Core Files (Read First)

- `src/lib.rs`: Module declarations
- `src/error.rs`: Error types (short, read first)
- `src/stack.rs`: Stack implementation (foundation)
- `src/evm.rs`: Main EVM engine (most important)

### Supporting Files

- `src/memory.rs`: Memory implementation
- `src/storage.rs`: Storage implementation
- `src/gas.rs`: Gas constants and functions
- `src/constants.rs`: Opcode enum definitions

### Example Files

- `src/main.rs`: Usage examples
- `src/evm_tests.rs`: Comprehensive test suite
- `src/test.rs`: Unit tests for components

### Documentation

- `README.md`: Project overview and features
- `STUDY_GUIDE.md`: This file!

---

## Common Questions

### Q: Why does ADD pop in that order?

**A**: EVM stack is LIFO. When you push [10, 20], 20 is on top. ADD needs to pop top first (20), then second (10), so it does `second + top = 10 + 20`.

### Q: Why does memory expand automatically?

**A**: EVM specification says reading/writing beyond current memory size is valid. It expands and zero-fills gaps. This simplifies contract code (no need to pre-allocate).

### Q: What's the difference between memory and storage?

**A**:

- **Memory**: Temporary, cleared between transactions, cheap operations
- **Storage**: Persistent, part of contract state, expensive operations

### Q: Why are storage operations so expensive?

**A**: Storage changes are written to the blockchain state. This requires disk I/O and affects all nodes. Memory is just in RAM.

### Q: What happens if gas runs out?

**A**: Execution stops immediately with `OutOfGas` error. All state changes are reverted (transaction fails).

### Q: Can I jump to any address?

**A**: No! Must jump to a JUMPDEST opcode (0x5b). This prevents jumping into middle of multi-byte opcodes.

---

## Resources

- [EVM Opcodes Reference](https://ethereum.org/en/developers/docs/evm/opcodes/)
- [EVM Yellow Paper](https://ethereum.github.io/yellowpaper/paper.pdf)
- [Ethereum Stack Exchange](https://ethereum.stackexchange.com/)
- [Rust Book](https://doc.rust-lang.org/book/) (if new to Rust)

---

## Conclusion

This codebase provides a solid foundation for understanding EVM internals. The architecture is clean, the code is readable, and the implementation follows EVM semantics correctly.

**Key Takeaways**:

- EVM is a stack-based virtual machine
- Gas accounting prevents infinite loops
- Memory expands automatically
- Storage is persistent but expensive

Start with `src/main.rs` and `src/stack.rs`, then dive into `src/evm.rs`. Use the tests to understand expected behavior. Most importantly, experiment and modify the code!

Happy learning! 🚀
