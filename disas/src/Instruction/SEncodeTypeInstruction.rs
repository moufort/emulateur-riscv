#[derive(Debug)]
pub enum SEncodeTypeInstruction {
    SB{func3: u8},
    SH{func3: u8},
    SW{func3: u8},
}

impl SEncodeTypeInstruction{
    pub fn all() -> Vec<SEncodeTypeInstruction> {
        vec![
            SEncodeTypeInstruction::SB {func3: 0b000},
            SEncodeTypeInstruction::SH {func3: 0b001},
            SEncodeTypeInstruction::SW {func3: 0b010},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        return (&"test est ce que ça marche").toString();
    }
}