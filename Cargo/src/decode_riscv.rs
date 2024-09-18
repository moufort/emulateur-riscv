use std::env;
use std::fs;

fn main() {
    // Récupérer le 1er argument passé en paramètre
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && &args[1] == "-h" {
        afficher_aide();
    } else {
        let file_path = &args[args.len() - 1];
        println!("{file_path}");
        extraire_ligne(file_path);
    }
}

fn extraire_ligne(file_path: &String){
    // LIRE UN FICHIER
    let contents = fs::read(file_path).unwrap();

    for byte_pair in contents.chunks_exact(4) {
        let short = u32::from_le_bytes([byte_pair[0],byte_pair[1],byte_pair[2],byte_pair[3]]);
        println!("{:b}",short);
        let seven_last = short & 0b111_1111;
        println!("{:07b}",seven_last);
    }
}


fn afficher_aide(){
    let contents = fs::read_to_string("./resources/decode_riscv_help.txt")
        .expect("Should have been able to read the file");

    println!("{contents}");
}

// STRUCTURE COMME EN C
// struct MessageDecode {
//     offset: String, // à modifier
//     value: i32,
//     opcode: String,
//     encoding: encodage,
// }

// fn show_decode_message(message: &MessageDecode) {
//     println!("{},{},{},{}\n", message.offset, message.value, message.opcode, message.encoding);
// }


// ENUM COMME EN C
