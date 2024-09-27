#[derive(Debug)]
pub enum UEncodeTypeInstruction {
    AUIPC{opcode: u32},
    LUI{opcode: u32},
}