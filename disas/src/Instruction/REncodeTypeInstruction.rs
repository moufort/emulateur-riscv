#[derive(Debug)]
pub enum REncodeTypeInstruction {
    ADD{opcode: u32, func3: u32, func7: u32},
    SUB{opcode: u32, func3: u32, func7: u32},
    SLL{opcode: u32, func3: u32, func7: u32},
    SLT{opcode: u32, func3: u32, func7: u32},
    SLTU{opcode: u32, func3: u32, func7: u32},
    XOR{opcode: u32, func3: u32, func7: u32},
    SRL{opcode: u32, func3: u32, func7: u32},
    SRA{opcode: u32, func3: u32, func7: u32},
    OR{opcode: u32, func3: u32, func7: u32},
    AND{opcode: u32, func3: u32, func7: u32},
}