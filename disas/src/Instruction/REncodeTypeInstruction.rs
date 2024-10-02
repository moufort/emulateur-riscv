#[derive(Debug)]
pub enum REncodeTypeInstruction {
    ADD{func3: u8, func7: u32},
    SUB{func3: u8, func7: u32},
    SLL{func3: u8},
    SLT{func3: u8},
    SLTU{func3: u8},
    XOR{func3: u8},
    SRL{func3: u8, func7: u32},
    SRA{func3: u8, func7: u32},
    OR{func3: u8},
    AND{func3: u8},
}

impl REncodeTypeInstruction{
    pub fn all() -> Vec<REncodeTypeInstruction> {
        vec![
            REncodeTypeInstruction::ADD {func3: 0b000, func7: 0b0000000},
            REncodeTypeInstruction::SUB {func3: 0b000, func7: 0b0100000},
            REncodeTypeInstruction::SLL {func3: 0b001},
            REncodeTypeInstruction::SLT {func3: 0b010},
            REncodeTypeInstruction::SLTU {func3: 0b011},
            REncodeTypeInstruction::XOR {func3: 0b100},
            REncodeTypeInstruction::SRL {func3: 0b101, func7: 0b0000000},
            REncodeTypeInstruction::SRA {func3: 0b101, func7: 0b0100000},
            REncodeTypeInstruction::OR {func3: 0b110},
            REncodeTypeInstruction::AND {func3: 0b111},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        return (&"test est ce que ça marche").toString();
    }
}