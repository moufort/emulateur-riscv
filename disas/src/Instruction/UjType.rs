// #[derive(Debug)]
// pub enum UjEncodeTypeInstruction {
//     JAJ {name: String, opcode: u32},
// }

// impl UjEncodeTypeInstruction{

//     pub fn all() -> Vec<UjEncodeTypeInstruction> {
//         vec![
//             UjEncodeTypeInstruction::JAJ {name: String::from("jaj"), opcode: 0b1101111},
//         ]
//     }

//     pub fn get_opcode(&self) -> u32 {
//         match self {
//             UjEncodeTypeInstruction::JAJ { opcode, .. } => *opcode,
//         }
//     }

//     pub fn get_name(&self) -> &String {
//         match self {
//             UjEncodeTypeInstruction::JAJ { name, .. } => name,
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
        (0b1101111) => String::from("jaj x{}, x{}, x{}", rd, rs1, rs2),
    }
}