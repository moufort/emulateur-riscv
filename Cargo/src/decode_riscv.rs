use std::env;
use std::fs;
fn main() {
    // RECUPERER 1ER ARGUMENT PASSER EN PARAMÉTRE
    let args: Vec<String> = env::args().collect();
    if &args[1] == "-h" {
        afficher_aide();
    } else {
        let file_path = &args[args.len() -1];

        println!("{file_path}");
        // decode(file_path);
        extraire_ligne(file_path);
    }
}

fn extraire_ligne(file_path: &String){
    // LIRE UN FICHIER
    let contents = fs::read(file_path).unwrap();
        // .expect("Should have been able to read the file");
    
    for byte_pair in contents.chunks_exact(4) {
        let short = u32::from_le_bytes([byte_pair[0], byte_pair[1], byte_pair[2], byte_pair[3]]);
        println!("{:x}", short);
        println!("{:x}", byte_pair[0]);
        println!("{:x}", byte_pair[1]);
    }


    // println!("With text:\n{contents}");
}

fn afficher_aide(){    
    let contents = fs::read_to_string("../../ressource/decode_riscv_help.txt")
        .expect("Should have been able to read the file");

    println!("{contents}");
}

// INITIALISE HASHMAP POUR OPCODE
fn initialiser_hashmap(){
    use std::collections::HashMap;

    let mut opcode = HashMap::new();

    opcode.insert(String::from("BRANCH"), 1100011);
    opcode.insert(String::from("JALR"), 1100111);
    opcode.insert(String::from("LOAD"), 0000011);
    opcode.insert(String::from("MISC-MEM"), 0001111);
    opcode.insert(String::from("OP-IMM"), 0010011);
    opcode.insert(String::from("SYSTEM"), 1110011);
    opcode.insert(String::from("JAL"), 1101111);
    opcode.insert(String::from("OP"), 0110011);
    opcode.insert(String::from("STORE"), 0100011);
    opcode.insert(String::from("AUIPC"), 0010111);
    opcode.insert(String::from("LUI"), 0110111);
}

// ENUM COMME EN C
// enum encodage{
//     I,
//     Sb,
//     R,
//     S,
//     Uj,
//     U
// }

// STRUCTURE COMME EN C
struct message_decode {
    offset: String, // à modifier
    value: i32,
    opcode: String,
    encoding: String,
}

fn show_decode_message(message: &message_decode) {
    println!("{},{},{},{}\n", message.offset, message.value, message.opcode, message.encoding);
}