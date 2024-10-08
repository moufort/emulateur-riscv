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
    let opcode = bytes & 0b111_1111;
    match InstructionType::instruction_line_String(bytes){
        Err(_err) => println!("instruction set error: invalid opcode: error value: 0x{:x} for {:08x} at offset {:08x}",opcode, bytes, offset),
        Ok(response) => {
            println!("{response}");
        }
    }
}

fn show_help(){
    let contents = fs::read_to_string("../res/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}