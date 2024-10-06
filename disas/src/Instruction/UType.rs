// #[derive(Debug)]
// pub enum UEncodeTypeInstruction {
//     AUIPC{name: String, opcode: u32},
//     LUI{name: String, opcode: u32},
// }

// impl UEncodeTypeInstruction{
//     pub fn all() -> Vec<UEncodeTypeInstruction> {
//         vec![
//             UEncodeTypeInstruction::AUIPC {name: String::from("auipc"), opcode: 0b0010111},
//             UEncodeTypeInstruction::LUI {name: String::from("lui"), opcode: 0b0110111},
//         ]
//     }

//     pub fn get_opcode(&self) -> u32 {
//         match self {
//             UEncodeTypeInstruction::AUIPC { opcode, .. } => *opcode,
//             UEncodeTypeInstruction::LUI { opcode, .. } => *opcode,
//         }
//     }

//     pub fn get_name(&self) -> &String {
//         match self {
//             UEncodeTypeInstruction::AUIPC { name, .. } => name,
//             UEncodeTypeInstruction::LUI { name, .. } => name,
//         }
//     }

//     pub fn get_line_String(bytes: u32) -> String {
//         let opcode = bytes & 0b1111111;
//         let instruc = Self::all().into_iter().find(|instruction| instruction.get_opcode() == opcode);
//         match instruc {
//             None => {return String::from("Error type U")},
//             Some(response) => {
//                 return response.get_name().to_string();
//             }
//         }
//     }
// }

pub fn get_line_String(bytes: u32) -> String {
    let opcode = 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let imm31 = (bytes >> 12);
    match (opcode) {
        (0b0010111) => String::from("auipc x{}, d{}", rd, imm31),
        (0b0110111) => String::from("lui x{}, d{}", rd, imm31),
    }
}