#[derive(Debug)]
pub enum IEncodeTypeInstruction {
    LB{opcode: u32, func3: u32, func7: u32, func12: u32},
    LH{opcode: u32, func3: u32, func7: u32, func12: u32},
    LW{opcode: u32, func3: u32, func7: u32, func12: u32},
    LBU{opcode: u32, func3: u32, func7: u32, func12: u32},
    LHU{opcode: u32, func3: u32, func7: u32, func12: u32},
    FENCE{opcode: u32, func3: u32, func7: u32, func12: u32},
    FENCETSO{opcode: u32, func3: u32, func7: u32, func12: u32},
    PAUSE{opcode: u32, func3: u32, func7: u32, func12: u32},
    ADDI{opcode: u32, func3: u32, func7: u32, func12: u32},
    SLTI{opcode: u32, func3: u32, func7: u32, func12: u32},
    SLTIU{opcode: u32, func3: u32, func7: u32, func12: u32},
    XORI{opcode: u32, func3: u32, func7: u32, func12: u32},
    ORI{opcode: u32, func3: u32, func7: u32, func12: u32},
    ANDI{opcode: u32, func3: u32, func7: u32, func12: u32},
    SLLI{opcode: u32, func3: u32, func7: u32, func12: u32},
    SRLI{opcode: u32, func3: u32, func7: u32, func12: u32},
    SRAI{opcode: u32, func3: u32, func7: u32, func12: u32},
    JALR{opcode: u32, func3: u32, func7: u32, func12: u32},
    ECALL{opcode: u32, func3: u32, func7: u32, func12: u32},
    EBREAK{opcode: u32, func3: u32, func7: u32, func12: u32},
}

impl REncodeTypeInstruction{
    pub fn all() -> Vec<REncodeTypeInstruction> {
        vec![
            REncodeTypeInstruction::LB {opcode: 0b, func3: 0b1100011, func7: u32, func12: u32},
            REncodeTypeInstruction::LH {opcode: 0b, func3: 0b1100111, func7: u32, func12: u32},
            REncodeTypeInstruction::LW {opcode: 0b, func3: 0b0000011, func7: u32, func12: u32},
            REncodeTypeInstruction::LBU {opcode: 0b, func3: 0b0001111, func7: u32, func12: u32},
            REncodeTypeInstruction::LHU {opcode: 0b, func3: 0b0010011, func7: u32, func12: u32},
            REncodeTypeInstruction::FENCE {opcode: 0b, func3: 0b1110011, func7: u32, func12: u32},
            REncodeTypeInstruction::FENCETSO {opcode: 0b, func3: 0b0000011, func7: u32, func12: u32},
            REncodeTypeInstruction::PAUSE {opcode: 0b, func3: 0b0001111, func7: u32, func12: u32},
            REncodeTypeInstruction::ADDI {opcode: 0b, func3: 0b0010011, func7: u32, func12: u32},
            REncodeTypeInstruction::SLTI {opcode: 0b, func3: 0b1110011, func7: u32, func12: u32},
            REncodeTypeInstruction::SLTIU {opcode: 0b, func3: 0b0001111, func7: u32, func12: u32},
            REncodeTypeInstruction::XORI {opcode: 0b, func3: 0b0010011, func7: u32, func12: u32},
            REncodeTypeInstruction::ORI {opcode: 0b, func3: 0b1110011, func7: u32, func12: u32},
            REncodeTypeInstruction::ANDI {opcode: 0b, func3: 0b0001111, func7: u32, func12: u32},
            REncodeTypeInstruction::SLLI {opcode: 0b, func3: 0b0010011, func7: u32, func12: u32},
            REncodeTypeInstruction::SRLI {opcode: 0b, func3: 0b1110011, func7: 0b0000000, func12: u32},
            REncodeTypeInstruction::SRAI {opcode: 0b, func3: 0b1110011, func7: 0b0100000, func12: u32},
            REncodeTypeInstruction::JALR {opcode: 0b, func3: 0b0001111, func7: u32, func12: u32},
            REncodeTypeInstruction::ECALL {opcode: 0b, func3: 0b0010011, func7: u32, func12: 0b000000000000},
            REncodeTypeInstruction::EBREAK {opcode: 0b, func3: 0b1110011, func7: u32, func12: 0b000000000001},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        return (&"test est ce que ça marche").toString();
    }
}