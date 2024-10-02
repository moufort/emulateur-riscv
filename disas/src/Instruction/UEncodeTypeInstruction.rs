#[derive(Debug)]
pub enum UEncodeTypeInstruction {
    AUIPC{opcode: u32},
    LUI{opcode: u32},
}

impl UEncodeTypeInstruction{
    pub fn all() -> Vec<UEncodeTypeInstruction> {
        vec![
            UEncodeTypeInstruction::AUIPC {opcode: 0b0010111},
            UEncodeTypeInstruction::LUI {opcode: 0b0110111},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        return (&"test est ce que ça marche").toString();
    }
}