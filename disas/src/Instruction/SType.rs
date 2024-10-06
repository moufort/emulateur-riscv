// #[derive(Debug)]
// pub enum SEncodeTypeInstruction {
//     SB{name: String, func3: u32},
//     SH{name: String, func3: u32},
//     SW{name: String, func3: u32},
// }

// impl SEncodeTypeInstruction{
//     pub fn all() -> Vec<SEncodeTypeInstruction> {
//         vec![
//             SEncodeTypeInstruction::SB {name: String::from("sb"), func3: 0b000},
//             SEncodeTypeInstruction::SH {name: String::from("sh"), func3: 0b001},
//             SEncodeTypeInstruction::SW {name: String::from("sw"), func3: 0b010},
//         ]
//     }

//     pub fn get_func3(&self) -> u32 {
//         match self {
//             SEncodeTypeInstruction::SB { func3, .. } => *func3,
//             SEncodeTypeInstruction::SH { func3, .. } => *func3,
//             SEncodeTypeInstruction::SW { func3, .. } => *func3,
//         }
//     }

//     pub fn get_name(&self) -> &String {
//         match self {
//             SEncodeTypeInstruction::SB { name, .. } => name,
//             SEncodeTypeInstruction::SH { name, .. } => name,
//             SEncodeTypeInstruction::SW { name, .. } => name,
//         }
//     }

//     pub fn get_line_String(bytes: u32) -> String {
//         let func3 = (bytes >> 11) & 0b111;
//         let instruc = Self::all().into_iter().find(|instruction| instruction.get_func3() == func3);
//         match instruc {
//             None => {return (&"Error type S").to_string()},
//             Some(response) => {
//                 return response.get_name().to_string();
//             }
//         }
//     }
// }

pub fn get_line_String(bytes: u32) -> String {
    let imm4 = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    let imm11 = (bytes >> 25);
    match (func3) {
        (0b000) => String::from("sb x{}, x{}, x{}", rd, rs1, rs2),
        (0b001) => String::from("sh x{}, x{}, x{}", rd, rs1, rs2),
        (0b010) => String::from("sw x{}, x{}, x{}", rd, rs1, rs2),
    }
}