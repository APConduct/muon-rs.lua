use std::fmt;

use crate::gc::Function;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum OpCode {
    // Stack operations
    Move,     // MOVE A B     | R(A) := R(B)
    LoadK,    // LOADK A Bx   | R(A) := K(Bx)
    LoadNil,  // LOADNIL A B  | R(A) := ... := R(B) := nil
    LoadBool, // LOADBOOL A B C | R(A) := B; if C then skip next

    // Arithmetic
    Add, // ADD A B C    | R(A) := R(B) + R(C)
    Sub, // SUB A B C    | R(A) := R(B) - R(C)
    Mul, // MUL A B C    | R(A) := R(B) * R(C)
    Div, // DIV A B C    | R(A) := R(B) / R(C)

    // Comparison
    Eq, // EQ A B C     | if (R(B) == R(C)) != A then skip next
    Lt, // LT A B C     | if (R(B) < R(C)) != A then skip next
    Le, // LE A B C     | if (R(B) <= R(C)) != A then skip next

    // Table operations
    NewTable, // NEWTABLE A B C | R(A) := {} (size = B,C)
    GetTable, // GETTABLE A B C | R(A) := R(B)[R(C)]
    SetTable, // SETTABLE A B C | R(A)[R(B)] := R(C)

    // Function calls
    Call,   // CALL A B C   | R(A)...R(A+C-2) := R(A)(R(A+1)...R(A+B-1))
    Return, // RETURN A B   | return R(A)...R(A+B-2)

    // Control flow
    Jmp, // JMP sBx      | pc += sBx
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Value(u64);

impl Value {
    pub const QUAN: u64 = 0x7FFC_0000_0000_0000;
    pub const SIGN_BIT: u64 = 0x8000_0000_0000_0000;
    pub const TAG_MASK: u64 = 0xFFFF_0000_0000_0000;
    pub const PAYLOAD_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

    pub const TAG_NIL: u64 = 0xFFFE_0000_0000_0000;
    pub const TAG_FALSE: u64 = 0xFFFD_0000_0000_0000;
    pub const TAG_TRUE: u64 = 0xFFFC_0000_0000_0000;
    pub const TAG_STRING: u64 = 0xFFFB_0000_0000_0000;
    pub const TAG_TABLE: u64 = 0xFFFA_0000_0000_0000;
    pub const TAG_FUNCTION: u64 = 0xFFF9_0000_0000_0000;

    pub fn nil() -> Self {
        Self(Self::TAG_NIL)
    }

    pub fn boolean(b: bool) -> Self {
        if b {
            Self(Self::TAG_TRUE)
        } else {
            Self(Self::TAG_FALSE)
        }
    }

    pub fn number(n: f64) -> Self {
        Self(n.to_bits())
    }

    pub fn string(ptr: *mut gc::String) -> Self {
        Value(Self::TAG_STRING | (ptr as u64 & Self::PAYLOAD_MASK))
    }

    pub fn is_nil(&self) -> bool {
        self.0 == Self::TAG_NIL
    }

    pub fn is_boolean(&self) -> bool {
        self.0 == Self::TAG_TRUE || self.0 == Self::TAG_FALSE
    }

    pub fn is_number(&self) -> bool {
        (self.0 & Self::QUAN) != Self::QUAN || (self.0 & Self::SIGN_BIT) != 0
    }

    pub fn is_string(&self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_STRING
    }

    pub fn is_table(&self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_TABLE
    }

    pub fn is_function(&self) -> bool {
        (self.0 & Self::TAG_MASK) == Self::TAG_FUNCTION
    }

    pub fn as_boolean(&self) -> Option<bool> {
        if self.0 == Self::TAG_TRUE {
            Some(true)
        } else if self.0 == Self::TAG_FALSE {
            Some(false)
        } else {
            None
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        if self.is_number() {
            Some(f64::from_bits(self.0))
        } else {
            None
        }
    }

    // pub fn as_string(&self) -> Option<&str> {
    //     if self.is_string() {
    //         unsafe {
    //             let ptr = self.0 as *mut GcString;
    //             Some(&(*ptr).value)
    //         }
    //     } else {
    //         None
    //     }
    // }

    // pub fn as_table(&self) -> Option<&Table> {
    //     if self.is_table() {
    //         unsafe {
    //             let ptr = self.0 as *mut Table;
    //             Some(&(*ptr))
    //         }
    //     } else {
    //         None
    //     }
    // }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_nil() {
            write!(f, "nil")
        } else if self.is_boolean() {
            write!(f, "{}", self.as_boolean().unwrap())
        } else if self.is_number() {
            write!(f, "{}", self.as_number().unwrap())
        } else if self.is_string() {
            write!(f, "string")
        } else if self.is_table() {
            write!(f, "table")
        } else if self.is_function() {
            write!(f, "function")
        } else {
            write!(f, "unknown")
        }
    }
}

pub mod gc {
    use std::collections::HashMap;

    use crate::{Value, gc};

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum Color {
        White,
        Grey,
        Black,
    }

    pub struct Header {
        col: Color,
        next: Option<*mut Header>,
    }

    impl Header {
        pub fn new() -> Self {
            Header {
                col: Color::White,
                next: None,
            }
        }
    }

    pub struct String {
        header: Header,
        data: Box<str>,
    }

    impl String {
        pub fn new(s: String) -> Self {
            String {
                header: Header::new(),
                data: s.into_boxed_str(),
            }
        }

        fn into_boxed_str(&self) -> Box<str> {
            self.data.clone()
        }

        pub fn as_str(&self) -> &str {
            &self.data
        }
    }

    pub struct Table {
        header: Header,
        arr: Vec<super::Value>,
        hash: HashMap<u64, super::Value>,
    }

    impl Table {
        pub fn new() -> Self {
            Table {
                header: Header::new(),
                arr: Vec::new(),
                hash: HashMap::new(),
            }
        }

        pub fn get(&self, key: super::Value) -> super::Value {
            if let Some(n) = key.as_number() {
                let idx = n as usize;
                if idx > 0 && idx <= self.arr.len() {
                    return self.arr[idx - 1];
                }
            }
            self.hash
                .get(&key.0)
                .copied()
                .unwrap_or(super::Value::nil())
        }

        pub fn set(&mut self, key: super::Value, value: super::Value) {
            if let Some(n) = key.as_number() {
                let idx = n as usize;
                if idx > 0 && idx <= self.arr.len() {
                    self.arr[idx - 1] = value;
                    return;
                }
            }
            self.hash.insert(key.0, value);
        }
    }

    pub struct Function {
        header: Header,
        pub code: Vec<super::Instruction>,
        pub constants: Vec<super::Value>,
        num_params: u8,
        pub num_registers: u8,
    }
    impl Function {
        pub fn new(code: Vec<super::Instruction>, constants: Vec<super::Value>) -> Box<Self> {
            let num_registers = code
                .iter()
                .filter_map(|instr| instr.max_register())
                .max()
                .map(|m| m + 1)
                .unwrap_or(0) as u8;
            Box::new(Function {
                header: Header::new(),
                code,
                constants,
                num_params: 0,
                num_registers,
            })
        }
    }
}

/// Instruction encoding (32-bit)
/// Format: [OpCode:6][A:8][B:9][C:9] or [OpCode:6][A:8][Bx:18]
#[derive(Debug, Clone, Copy)]
pub struct Instruction(u32);

impl Instruction {
    pub fn new_abc(op: OpCode, a: u8, b: u16, c: u16) -> Self {
        let instr = (op as u32)
            | ((a as u32) << 6)
            | ((b as u32 & 0x1FF) << 14)
            | ((c as u32 & 0x1FF) << 23);
        Instruction(instr)
    }

    pub fn new_abx(op: OpCode, a: u8, bx: u32) -> Self {
        let instr = (op as u32) | ((a as u32) << 6) | ((bx & 0x3FFFF) << 14);
        Instruction(instr)
    }

    pub fn opcode(&self) -> OpCode {
        unsafe { std::mem::transmute((self.0 & 0x3F) as u8) }
    }

    pub fn a(&self) -> u8 {
        ((self.0 >> 6) & 0xFF) as u8
    }

    pub fn b(&self) -> u16 {
        ((self.0 >> 14) & 0x1FF) as u16
    }

    pub fn c(&self) -> u16 {
        ((self.0 >> 23) & 0x1FF) as u16
    }

    pub fn bx(&self) -> u32 {
        (self.0 >> 14) & 0x3FFFF
    }

    pub fn max_register(&self) -> Option<usize> {
        match self.opcode() {
            OpCode::Move => Some(self.a().max(self.b() as u8) as usize),
            OpCode::LoadK => Some(self.a() as usize),
            OpCode::LoadNil => Some(self.a().max(self.b() as u8) as usize),
            OpCode::Add | OpCode::Sub | OpCode::Mul | OpCode::Div => {
                Some(self.a().max(self.b() as u8).max(self.c() as u8) as usize)
            }
            OpCode::Return | OpCode::Jmp => None,
            _ => None,
        }
    }
}

// ============================================================================
// GC OBJECTS - Mark-sweep foundation
// ============================================================================

#[derive(Debug, Clone)]
pub struct CallFrame {
    func: *mut Function,
    ip: usize,
    base: usize,
}

#[derive(Debug, Clone)]
pub struct State {
    registers: Vec<Value>,
    call_stack: Vec<CallFrame>,
    gc_objects: Vec<Box<*mut gc::Header>>,
}

impl State {
    pub fn new() -> Self {
        State {
            registers: Vec::new(),
            call_stack: Vec::new(),
            gc_objects: Vec::new(),
        }
    }

    pub fn execute(&mut self, func: *mut gc::Function) -> Result<Value, String> {
        let func_ref = unsafe { &*func };
        let base = 0;
        self.registers
            .resize(base + func_ref.num_registers as usize, Value::nil());

        let frame = CallFrame { func, ip: 0, base };

        self.call_stack.push(frame);

        loop {
            let last_frame_index = self
                .call_stack
                .len()
                .checked_sub(1)
                .ok_or("Call stack empty")?;

            // Borrow the frame immutably to avoid mutable borrow conflicts
            let (frame_func, frame_ip, frame_base) = {
                let frame = &self.call_stack[last_frame_index];
                (frame.func, frame.ip, frame.base)
            };

            let func = unsafe { &*frame_func };

            let intr = func.code[frame_ip].clone();

            // Create a local variable to avoid borrowing self.call_stack mutably multiple times
            let mut frame = self.call_stack[last_frame_index].clone();
            frame.ip += 1;

            // Update the frame in the call stack after incrementing the instruction pointer
            if let Some(stack_frame) = self.call_stack.get_mut(last_frame_index) {
                *stack_frame = frame;
            }

            // Pass the updated frame to execute_instruction
            let updated_frame = self.call_stack[last_frame_index].clone();
            if let Some(value) = self.execute_instruction(intr, &mut updated_frame.clone(), func)? {
                return Ok(value);
            }
        }
    }
    fn execute_instruction(
        &mut self,
        instr: Instruction,
        frame: &mut CallFrame,
        func: &gc::Function,
    ) -> Result<Option<Value>, String> {
        let a = frame.base + instr.a() as usize;

        match instr.opcode() {
            OpCode::Move => {
                let b = frame.base + instr.b() as usize;
                self.registers[a] = self.registers[b];
            }
            OpCode::LoadK => {
                let bx = instr.bx() as usize;
                self.registers[a] = func.constants[bx];
            }
            OpCode::LoadNil => {
                let b = frame.base + instr.b() as usize;
                for i in a..=b {
                    self.registers[i] = Value::nil();
                }
            }
            OpCode::Add => {
                let b = frame.base + instr.b() as usize;
                let c = frame.base + instr.c() as usize;
                let vb = self.registers[b].as_number().ok_or("Not a number")?;
                let vc = self.registers[c].as_number().ok_or("Not a number")?;
                self.registers[a] = Value::number(vb + vc);
            }
            OpCode::Sub => {
                let b = frame.base + instr.b() as usize;
                let c = frame.base + instr.c() as usize;
                let vb = self.registers[b].as_number().ok_or("Not a number")?;
                let vc = self.registers[c].as_number().ok_or("Not a number")?;
                self.registers[a] = Value::number(vb - vc);
            }
            OpCode::Mul => {
                let b = frame.base + instr.b() as usize;
                let c = frame.base + instr.c() as usize;
                let vb = self.registers[b].as_number().ok_or("Not a number")?;
                let vc = self.registers[c].as_number().ok_or("Not a number")?;
                self.registers[a] = Value::number(vb * vc);
            }
            OpCode::Div => {
                let b = frame.base + instr.b() as usize;
                let c = frame.base + instr.c() as usize;
                let vb = self.registers[b].as_number().ok_or("Not a number")?;
                let vc = self.registers[c].as_number().ok_or("Not a number")?;
                self.registers[a] = Value::number(vb / vc);
            }
            OpCode::Return => {
                let value = self.registers[frame.base];
                self.call_stack.pop();
                return Ok(Some(value));
            }
            OpCode::Jmp => {
                let offset = instr.bx() as i32 - 0x20000;
                frame.ip = (frame.ip as i32 + offset) as usize;
            }
            _ => return Err(format!("Unimplemented opcode: {:?}", instr.opcode())),
        }

        Ok(None)
    }
}

// ============================================================================
// PUBLIC API
// ============================================================================

pub struct LuaRuntime {
    state: State,
}

impl LuaRuntime {
    pub fn new() -> Self {
        LuaRuntime {
            state: State::new(),
        }
    }

    /// Execute bytecode manually (for testing/benchmarking)
    pub fn execute_bytecode(
        &mut self,
        code: Vec<Instruction>,
        constants: Vec<Value>,
    ) -> Result<Value, String> {
        let func = Function::new(code, constants);
        let func_ptr = Box::into_raw(func);
        self.state.execute(func_ptr)
    }
}

// ============================================================================
// TESTS & EXAMPLES
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_representation() {
        let nil = Value::nil();
        assert!(nil.is_nil());

        let num = Value::number(42.0);
        assert_eq!(num.as_number(), Some(42.0));

        let bool_true = Value::boolean(true);
        assert_eq!(bool_true.as_boolean(), Some(true));
    }

    #[test]
    fn test_simple_arithmetic() {
        let mut runtime = LuaRuntime::new();

        // Bytecode for: return 10 + 20
        let code = vec![
            Instruction::new_abx(OpCode::LoadK, 0, 0),  // R0 = K0 (10)
            Instruction::new_abx(OpCode::LoadK, 1, 1),  // R1 = K1 (20)
            Instruction::new_abc(OpCode::Add, 0, 0, 1), // R0 = R0 + R1
            Instruction::new_abc(OpCode::Return, 0, 0, 0), // return R0
        ];

        let constants = vec![Value::number(10.0), Value::number(20.0)];

        let result = runtime.execute_bytecode(code, constants).unwrap();
        assert_eq!(result.as_number(), Some(30.0));
    }

    #[test]
    fn test_nan_boxing_size() {
        assert_eq!(std::mem::size_of::<Value>(), 8);
    }
}

fn main() {
    println!("Lua Runtime Foundation");
    println!("======================");
    println!("Value size: {} bytes", std::mem::size_of::<Value>());
    println!(
        "Instruction size: {} bytes",
        std::mem::size_of::<Instruction>()
    );

    // Simple demo
    let mut runtime = LuaRuntime::new();

    let code = vec![
        Instruction::new_abx(OpCode::LoadK, 0, 0),
        Instruction::new_abx(OpCode::LoadK, 1, 1),
        Instruction::new_abc(OpCode::Mul, 0, 0, 1),
        Instruction::new_abc(OpCode::Return, 0, 0, 0),
    ];

    let constants = vec![Value::number(6.0), Value::number(7.0)];

    match runtime.execute_bytecode(code, constants) {
        Ok(result) => println!("Result: {:?}", result),
        Err(e) => println!("Error: {}", e),
    }
}
