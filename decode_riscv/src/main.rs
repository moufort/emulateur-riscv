use std::env;
use std::fs;

use std::process::exit;
use std::path::Path;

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

fn show_help(){
    let contents = fs::read_to_string("../res/help_text/decode_riscv_help.txt")
        .expect("Should have been able to read the file");

    println!("{contents}");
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
    match from_opcode(opcode) {
        // CE N'EST PAS L'OPCODE APRÉS INSTRUCTION, JSP CE QU'IL FAUT METTRE
        Err(_err) => println!("instruction set error: invalid opcode: error value: 0x{:x} at offset {:08x} for word {:08x}",opcode, offset, bytes),
        Ok(response) => {
            println!("{:08x},{:08x},{response}", offset, bytes);
        }
    }
}

fn from_opcode(opcode: u32) -> Result<String, String> {
    match opcode {
        0b1100011 => Ok(String::from("BRANCH,Sb")),
        0b1100111 => Ok(String::from("JALR,I")),
        0b0000011 => Ok(String::from("LOAD,I")),
        0b0001111 => Ok(String::from("MISCMEM,I")),
        0b0010011 => Ok(String::from("OPIMM,I")),
        0b1110011 => Ok(String::from("SYSTEM,I")),
        0b1101111 => Ok(String::from("JAL,Uj")),
        0b0110011 => Ok(String::from("OP,R")),
        0b0100011 => Ok(String::from("STORE,S")),
        0b0010111 => Ok(String::from("AUIPC,U")),
        0b0110111 => Ok(String::from("LUI,U")),
        _ => Err(String::from("error")),
    }
}