use std::env;
use std::fs;

use std::process::exit;
use std::path::Path;

mod Instruction;

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Some(_) = args.iter().position(|x| (*x == String::from("-h") || *x == String::from("--help"))) {
        show_help();
        exit(0);
    }

    let file_path = &args[args.len() - 1];
    if Path::new(file_path).exists() {
        println!("{file_path}");
        extract_line(file_path);
    }else{
        eprintln!("Le fichier {} n'existe pas", file_path);
        exit(1);
    }
}

fn extract_line(file_path: &String){
    // LIRE UN FICHIER
    let contents = fs::read(file_path).unwrap();

    let mut offset = 0b0000;

    for byte_pair in contents.chunks(4) {
        let short = if byte_pair.len() == 4 {
            // Si nous avons un chunk complet de 4 octets
            u32::from_le_bytes([byte_pair[0], byte_pair[1], byte_pair[2], byte_pair[3]])
        } else {
            // Si nous avons un chunk partiel (moins de 4 octets), on complète avec des zéros devant
            let  padded = [0u8; 4];
            u32::from_le_bytes(padded)
        };
        decode_message(short, offset);
        offset = offset + 0b0100;
    }
}

fn decode_message(bytes: u32, offset: u32){
    let opcode = bytes & 0b111_1111;
    match Instruction::instruction_line_String(bytes){
        Err(_err) => println!("instruction set error: invalid opcode: error value: 0x{:x} for {:08x} at offset {:08x}",opcode, bytes, offset),
        Ok(response) => {
            println!("{:08x}: {response}", offset);
        }
    }
}

fn show_help(){
    let contents = fs::read_to_string("../res/help_text/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}