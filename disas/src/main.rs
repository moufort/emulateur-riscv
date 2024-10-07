use std::env;
use std::fs;

mod Instruction;

fn main() {
    // Récupérer le 1er argument passé en paramètre
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && &args[1] == "-h" {
        show_help();
    } else {
        let file_path = &args[args.len() - 1];
        println!("{file_path}");
        extract_line(file_path);
    }
}

fn extract_line(file_path: &String){
    // LIRE UN FICHIER
    let contents = fs::read(file_path).unwrap();

    let mut offset = 0b0000;

    for byte_pair in contents.chunks_exact(4) {
        // PROBLEME, IL FAUT CHANGER CHUNKS_EXACT CAR SI DERNIER CHUNKS EST > 4 OCTET, ALORS IL EST PAS PRIS, IL FAUDRAIT
        let short = u32::from_le_bytes([byte_pair[0],byte_pair[1],byte_pair[2],byte_pair[3]]);
        decode_message(short, offset);
        offset = offset + 0b0100;
    }
}

fn decode_message(bytes: u32, offset: u32){
    // let opcode = bytes & 0b111_1111;
    // match InstructionType::from_opcode(opcode) {
    //     // CE N'EST PAS L'OPCODE APRÉS INSTRUCTION, JSP CE QU'IL FAUT METTRE
    //     None => println!("Instruction 0x{:08x} is not supported at offset {:08x} for word {:08x}",opcode, offset, bytes),
    //     Some(instruct) => {
    //         let encoding = instruct.get_encoding();
    //         let name = instruct.get_name();
    //         println!("{:08x}, {:08x}, {name}, {:?}",offset,bytes, encoding);
    //     }
    // }

    // match InstructionType::instruction_line_String(bytes){
    //     None => println!("Instruction 0x{:08x} is not supported at offset {:08x} for word {:08x}",offset, offset, bytes),
    //     Some(response) => {
    //         println!("{response}");
    //     }
    // }

    // match InstructionType::instruction_line_String(bytes){
    //     Err => println!("Instruction 0x{:08x} is not supported at offset {:08x} for word {:08x}",offset, offset, bytes),
    //     Ok(response) => {
    //         println!("{response}");
    //     }
    // }
    println!("{}", Instruction::instruction_line_String(bytes));
}

fn show_help(){
    let contents = fs::read_to_string("../res/decode_riscv_help.txt")
        .expect("Should have been able to read the file");

    println!("{contents}");
}
