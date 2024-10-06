// #[derive(Debug)]
// pub enum IEncodeTypeInstruction {
//     LB{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     LH{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     LW{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     LBU{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     LHU{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     FENCE{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     FENCETSO{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     PAUSE{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     ADDI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     SLTI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     SLTIU{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     XORI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     ORI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     ANDI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     SLLI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     SRLI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     SRAI{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     JALR{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     ECALL{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
//     EBREAK{name: String, opcode: u32, func3: u32, func7: u32, func12: u32},
// }

// impl IEncodeTypeInstruction{
//     pub fn all() -> Vec<IEncodeTypeInstruction> {
//         vec![
//             IEncodeTypeInstruction::LB {name: String::from("lb"), opcode: 0b0000011, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::LH {name: String::from("lh"), opcode: 0b0000011, func3: 0b001, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::LW {name: String::from("lw"), opcode: 0b0000011, func3: 0b010, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::LBU {name: String::from("lbu"), opcode: 0b0000011, func3: 0b100, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::LHU {name: String::from("lhu"), opcode: 0b0000011, func3: 0b101, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::FENCE {name: String::from("fence"), opcode: 0b0001111, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::FENCETSO {name: String::from("fencetso"), opcode: 0b0001111, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::PAUSE {name: String::from("pause"), opcode: 0b0001111, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::ADDI {name: String::from("addi"), opcode: 0b0010011, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::SLTI {name: String::from("slti"), opcode: 0b0010011, func3: 0b010, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::SLTIU {name: String::from("sltiu"), opcode: 0b0010011, func3: 0b011, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::XORI {name: String::from("xori"), opcode: 0b0010011, func3: 0b100, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::ORI {name: String::from("ori"), opcode: 0b0010011, func3: 0b110, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::ANDI {name: String::from("andi"), opcode: 0b0010011, func3: 0b111, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::SLLI {name: String::from("slli"), opcode: 0b0010011, func3: 0b001, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::SRLI {name: String::from("srli"), opcode: 0b0010011, func3: 0b101, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::SRAI {name: String::from("srai"), opcode: 0b0010011, func3: 0b101, func7: 0b0100000, func12: 0b000000000000},
//             IEncodeTypeInstruction::JALR {name: String::from("jajr"), opcode: 0b1100111, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::ECALL {name: String::from("ecall"), opcode: 0b1110011, func3: 0b000, func7: 0b0000000, func12: 0b000000000000},
//             IEncodeTypeInstruction::EBREAK {name: String::from("ebreak"), opcode: 0b1110011, func3: 0b000, func7: 0b0000000, func12: 0b000000000001},
//         ]
//     }

//     pub fn get_name(&self) -> &String {
//         match self {
//             IEncodeTypeInstruction::LB { name, .. } => name,
//             IEncodeTypeInstruction::LH { name, .. } => name,
//             IEncodeTypeInstruction::LW { name, .. } => name,
//             IEncodeTypeInstruction::LBU { name, .. } => name,
//             IEncodeTypeInstruction::LHU { name, .. } => name,
//             IEncodeTypeInstruction::FENCE { name, .. } => name,
//             IEncodeTypeInstruction::FENCETSO { name, .. } => name,
//             IEncodeTypeInstruction::PAUSE { name, .. } => name,
//             IEncodeTypeInstruction::ADDI { name, .. } => name,
//             IEncodeTypeInstruction::SLTI { name, .. } => name,
//             IEncodeTypeInstruction::SLTIU { name, .. } => name,
//             IEncodeTypeInstruction::XORI { name, .. } => name,
//             IEncodeTypeInstruction::ORI { name, .. } => name,
//             IEncodeTypeInstruction::ANDI { name, .. } => name,
//             IEncodeTypeInstruction::SLLI { name, .. } => name,
//             IEncodeTypeInstruction::SRLI { name, .. } => name,
//             IEncodeTypeInstruction::SRAI { name, .. } => name,
//             IEncodeTypeInstruction::JALR { name, .. } => name,
//             IEncodeTypeInstruction::ECALL { name, .. } => name,
//             IEncodeTypeInstruction::EBREAK { name, .. } => name,
//         }
//     }

//     pub fn get_opcode(&self) -> u32 {
//         match self {
//             IEncodeTypeInstruction::LB { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::LH { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::LW { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::LBU { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::LHU { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::FENCE { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::FENCETSO { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::PAUSE { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::ADDI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::SLTI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::SLTIU { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::XORI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::ORI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::ANDI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::SLLI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::SRLI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::SRAI { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::JALR { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::ECALL { opcode, .. } => *opcode,
//             IEncodeTypeInstruction::EBREAK { opcode, .. } => *opcode,
//         }
//     }

//     pub fn get_func3(&self) -> u32 {
//         match self {
//             IEncodeTypeInstruction::LB { func3, .. } => *func3,
//             IEncodeTypeInstruction::LH { func3, .. } => *func3,
//             IEncodeTypeInstruction::LW { func3, .. } => *func3,
//             IEncodeTypeInstruction::LBU { func3, .. } => *func3,
//             IEncodeTypeInstruction::LHU { func3, .. } => *func3,
//             IEncodeTypeInstruction::FENCE { func3, .. } => *func3,
//             IEncodeTypeInstruction::FENCETSO { func3, .. } => *func3,
//             IEncodeTypeInstruction::PAUSE { func3, .. } => *func3,
//             IEncodeTypeInstruction::ADDI { func3, .. } => *func3,
//             IEncodeTypeInstruction::SLTI { func3, .. } => *func3,
//             IEncodeTypeInstruction::SLTIU { func3, .. } => *func3,
//             IEncodeTypeInstruction::XORI { func3, .. } => *func3,
//             IEncodeTypeInstruction::ORI { func3, .. } => *func3,
//             IEncodeTypeInstruction::ANDI { func3, .. } => *func3,
//             IEncodeTypeInstruction::SLLI { func3, .. } => *func3,
//             IEncodeTypeInstruction::SRLI { func3, .. } => *func3,
//             IEncodeTypeInstruction::SRAI { func3, .. } => *func3,
//             IEncodeTypeInstruction::JALR { func3, .. } => *func3,
//             IEncodeTypeInstruction::ECALL { func3, .. } => *func3,
//             IEncodeTypeInstruction::EBREAK { func3, .. } => *func3,
//         }
//     }

//     pub fn get_func7(&self) -> u32 {
//         match self {
//             IEncodeTypeInstruction::LB { func7, .. } => *func7,
//             IEncodeTypeInstruction::LH { func7, .. } => *func7,
//             IEncodeTypeInstruction::LW { func7, .. } => *func7,
//             IEncodeTypeInstruction::LBU { func7, .. } => *func7,
//             IEncodeTypeInstruction::LHU { func7, .. } => *func7,
//             IEncodeTypeInstruction::FENCE { func7, .. } => *func7,
//             IEncodeTypeInstruction::FENCETSO { func7, .. } => *func7,
//             IEncodeTypeInstruction::PAUSE { func7, .. } => *func7,
//             IEncodeTypeInstruction::ADDI { func7, .. } => *func7,
//             IEncodeTypeInstruction::SLTI { func7, .. } => *func7,
//             IEncodeTypeInstruction::SLTIU { func7, .. } => *func7,
//             IEncodeTypeInstruction::XORI { func7, .. } => *func7,
//             IEncodeTypeInstruction::ORI { func7, .. } => *func7,
//             IEncodeTypeInstruction::ANDI { func7, .. } => *func7,
//             IEncodeTypeInstruction::SLLI { func7, .. } => *func7,
//             IEncodeTypeInstruction::SRLI { func7, .. } => *func7,
//             IEncodeTypeInstruction::SRAI { func7, .. } => *func7,
//             IEncodeTypeInstruction::JALR { func7, .. } => *func7,
//             IEncodeTypeInstruction::ECALL { func7, .. } => *func7,
//             IEncodeTypeInstruction::EBREAK { func7, .. } => *func7,
//         }
//     }

//     pub fn get_func12(&self) -> u32 {
//         match self {
//             IEncodeTypeInstruction::LB { func12, .. } => *func12,
//             IEncodeTypeInstruction::LH { func12, .. } => *func12,
//             IEncodeTypeInstruction::LW { func12, .. } => *func12,
//             IEncodeTypeInstruction::SLTIU { func12, .. } => *func12,
//             IEncodeTypeInstruction::XORI { func12, .. } => *func12,
//             IEncodeTypeInstruction::ORI { func12, .. } => *func12,
//             IEncodeTypeInstruction::ANDI { func12, .. } => *func12,
//             IEncodeTypeInstruction::SLLI { func12, .. } => *func12,
//             IEncodeTypeInstruction::SRLI { func12, .. } => *func12,
//             IEncodeTypeInstruction::SRAI { func12, .. } => *func12,
//             IEncodeTypeInstruction::JALR { func12, .. } => *func12,
//             IEncodeTypeInstruction::ECALL { func12, .. } => *func12,
//             IEncodeTypeInstruction::EBREAK { func12, .. } => *func12,
//         }
//     }

//     pub fn get_line_String(bytes: u32) -> String {
//         let opcode = bytes & 0b1111111;
//         let func3 = (bytes >> 12) & 0b111;
//         let func7 = (bytes >> 25);
//         println!("func 7 {:08b}", func7);
//         let instruc = Self::all().into_iter().find(|instruction| (instruction.get_opcode() == opcode ) && (instruction.get_func3() == func3) /* && (instruction.get_func7() == func7) */);
//         match instruc {
//             None => return (&"Error type I").to_string(),
//             Some(response) => {
//                 return response.get_name().to_string();
//             }
//         }
        
//     }
// }

pub fn get_line_String(bytes: u32) -> String {
    let rd = 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let func7 = (bytes >> 25);
    let func12 = (bytes >> 20);
    match (opcode, func3) {
        (0b0000011, 0b000) => String::from("lb x{}, x{}, x{}", rd, rs1, func12),
        (0b0000011, 0b001) => String::from("lh x{}, x{}, x{}", rd, rs1, func12),
        (0b0000011, 0b010) => String::from("lw x{}, x{}, x{}", rd, rs1, func12),
        (0b0000011, 0b100) => String::from("lbu x{}, x{}, x{}", rd, rs1, func12),
        (0b0000011, 0b101) => String::from("lhu x{}, x{}, x{}", rd, rs1, func12),
        (0b0001111, 0b000) => String::from("fence x{}, x{}, x{}", rd, rs1, func12),
        (0b0001111, 0b000) => String::from("fencetso x{}, x{}, x{}", rd, rs1, func12),
        (0b0001111, 0b000) => String::from("pause x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b000) => String::from("addi x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b010) => String::from("slti x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b011) => String::from("sltiu x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b100) => String::from("xori x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b110) => String::from("ori x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b111) => String::from("andi x{}, x{}, x{}", rd, rs1, func12),
        (0b0010011, 0b001) => String::from("slli x{}, x{}, x{}", rd, rs1, func12),

        (0b0010011, 0b101) => {
            match (func7){
                (0b0000000) => String::from("srli x{}, x{}, x{}", rd, rs1, func12),
                (0b0100000) => String::from("srai x{}, x{}, x{}", rd, rs1, func12),
            }
        },

        (0b1100111, 0b000) => String::from("jajr x{}, x{}, x{}", rd, rs1, func12),

        (0b1110011, 0b000) =>  {
            match (func12){
                (0b000000000000) => String::from("ecall"),
                (0b000000000001) => String::from("ebreak"),
            }
        },
    }
}