// #[derive(Debug)]
// pub enum REncodeTypeInstruction {
//     ADD{name: String, func3: u32, func7: u32},
//     SUB{name: String, func3: u32, func7: u32},
//     SLL{name: String, func3: u32, func7: u32},
//     SLT{name: String, func3: u32, func7: u32},
//     SLTU{name: String, func3: u32, func7: u32},
//     XOR{name: String, func3: u32, func7: u32},
//     SRL{name: String, func3: u32, func7: u32},
//     SRA{name: String, func3: u32, func7: u32},
//     OR{name: String, func3: u32, func7: u32},
//     AND{name: String, func3: u32, func7: u32},
// }

// impl REncodeTypeInstruction{
//     pub fn all() -> Vec<REncodeTypeInstruction> {
//         vec![
//             REncodeTypeInstruction::ADD {name: String::from("add"), func3: 0b000, func7: 0b0000000},
//             REncodeTypeInstruction::SUB {name: String::from("sub"), func3: 0b000, func7: 0b0100000},
//             REncodeTypeInstruction::SLL {name: String::from("sll"), func3: 0b001, func7: 0b0000000},
//             REncodeTypeInstruction::SLT {name: String::from("slt"), func3: 0b010, func7: 0b0000000},
//             REncodeTypeInstruction::SLTU {name: String::from("sltu"), func3: 0b011, func7: 0b0000000},
//             REncodeTypeInstruction::XOR {name: String::from("xor"), func3: 0b100, func7: 0b0000000},
//             REncodeTypeInstruction::SRL {name: String::from("srl"), func3: 0b101, func7: 0b0000000},
//             REncodeTypeInstruction::SRA {name: String::from("sra"), func3: 0b101, func7: 0b0100000},
//             REncodeTypeInstruction::OR {name: String::from("or"), func3: 0b110, func7: 0b0000000},
//             REncodeTypeInstruction::AND {name: String::from("and"), func3: 0b111, func7: 0b0000000},
//         ]
//     }

//     pub fn get_func3(&self) -> u32 {
//         match self {
//             REncodeTypeInstruction::ADD { func3, .. } => *func3,
//             REncodeTypeInstruction::SUB { func3, .. } => *func3,
//             REncodeTypeInstruction::SLL { func3, .. } => *func3,
//             REncodeTypeInstruction::SLT { func3, .. } => *func3,
//             REncodeTypeInstruction::SLTU { func3, .. } => *func3,
//             REncodeTypeInstruction::XOR { func3, .. } => *func3,
//             REncodeTypeInstruction::SRL { func3, .. } => *func3,
//             REncodeTypeInstruction::SRA { func3, .. } => *func3,
//             REncodeTypeInstruction::OR { func3, .. } => *func3,
//             REncodeTypeInstruction::AND { func3, .. } => *func3,
//         }
//     }

//     pub fn get_func7(&self) -> u32 {
//         match self {
//             REncodeTypeInstruction::ADD { func7, .. } => *func7,
//             REncodeTypeInstruction::SUB { func7, .. } => *func7,
//             REncodeTypeInstruction::SLL { func7, .. } => *func7,
//             REncodeTypeInstruction::SLT { func7, .. } => *func7,
//             REncodeTypeInstruction::SLTU { func7, .. } => *func7,
//             REncodeTypeInstruction::XOR { func7, .. } => *func7,
//             REncodeTypeInstruction::SRL { func7, .. } => *func7,
//             REncodeTypeInstruction::SRA { func7, .. } => *func7,
//             REncodeTypeInstruction::OR { func7, .. } => *func7,
//             REncodeTypeInstruction::AND { func7, .. } => *func7,
//         }
//     }

//     pub fn get_name(&self) -> &String {
//         match self {
//             REncodeTypeInstruction::ADD { name, .. } => name,
//             REncodeTypeInstruction::SUB { name, .. } => name,
//             REncodeTypeInstruction::SLL { name, .. } => name,
//             REncodeTypeInstruction::SLT { name, .. } => name,
//             REncodeTypeInstruction::SLTU { name, .. } => name,
//             REncodeTypeInstruction::XOR { name, .. } => name,
//             REncodeTypeInstruction::SRL { name, .. } => name,
//             REncodeTypeInstruction::SRA { name, .. } => name,
//             REncodeTypeInstruction::OR { name, .. } => name,
//             REncodeTypeInstruction::AND { name, .. } => name,
//         }
//     }

//     pub fn get_line_String(bytes: u32) -> String {
//         let func3 = (bytes >> 11) & 0b111;
//         let func7 = 0b0;
//         let instruc = Self::all().into_iter().find(|instruction| (instruction.get_func3() == func3) && (instruction.get_func7() == func7));
//         match instruc {
//             None => return (&"Error type R").to_string(),
//             Some(response) => {
//                 return response.get_name().to_string();
//             }
//         }
//     }
// }


pub fn get_line_String(bytes: u32) -> String {
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    let func7 = (bytes >> 25);
    match (func3, func7) {
        (0b000, 0b0000000) => String::from("add x{}, x{}, x{}", rd, rs1, rs2),
        (0b000, 0b0100000) => String::from("sub x{}, x{}, x{}", rd, rs1, rs2),
        (0b001, 0b0000000) => String::from("sll x{}, x{}, x{}", rd, rs1, rs2),
        (0b010, 0b0000000) => String::from("slt x{}, x{}, x{}", rd, rs1, rs2),
        (0b011, 0b0000000) => String::from("sltu x{}, x{}, x{}", rd, rs1, rs2),
        (0b100, 0b0000000) => String::from("xor x{}, x{}, x{}", rd, rs1, rs2),
        (0b101, 0b0000000) => String::from("srl x{}, x{}, x{}", rd, rs1, rs2),
        (0b101, 0b0100000) => String::from("sra x{}, x{}, x{}", rd, rs1, rs2),
        (0b110, 0b0000000) => String::from("or x{}, x{}, x{}", rd, rs1, rs2),
        (0b111, 0b0000000) => String::from("and x{}, x{}, x{}", rd, rs1, rs2),
    }
}