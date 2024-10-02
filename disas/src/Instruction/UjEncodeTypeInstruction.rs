#[derive(Debug)]
pub enum UjEncodeTypeInstruction {
    JAJ {opcode: u32},
}

impl UjEncodeTypeInstruction{
    pub fn all() -> Vec<UjEncodeTypeInstruction> {
        vec![
            UjEncodeTypeInstruction::JAJ {opcode: 0b1100011},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        return (&"test est ce que ça marche").toString();
    }
}