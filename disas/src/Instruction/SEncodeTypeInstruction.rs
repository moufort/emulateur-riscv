#[derive(Debug)]
pub enum SEncodeTypeInstruction {
    SB{opcode: u32, func3: u32},
    SH{opcode: u32, func3: u32},
    SW{opcode: u32, func3: u32},
}