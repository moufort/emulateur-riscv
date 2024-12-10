use std::env;
use std::fs;

mod Emul;
mod Instruction;
mod Cpu;
mod Memory;

fn main() {
    // Récupérer le 1er argument passé en paramètre
    let args: Vec<String> = env::args().collect();
    println!("contains -v :{}", args.contains(&String::from("-v")));

    if let Some(index) = args.iter().position(|x| *x == String::from("-v")) {
        println!("L'index de -v est {}", index);
    } else {
        println!("-v n'est pas dans le vecteur");
    } 
    
    // verifier pour chaque option que l'on a besoin
    // verifier aprés chaque option que la valeur associé est correcte
    // verifier si -V ou -h ont été fait en premier, si oui alors on fait rien d'autre
    // regarder sur la vm avec rivemul -h pour plus de précision
    
    println!("args 0  :{}", args[0]);
    if args.len() > 1 && &args[1] == "-h" {
        show_help();
    } else {
        let file_path = &args[args.len() - 1];
        let mut emul = Emul::Emul::init();
        emul.load_file(file_path);
        emul.emu_loop();
    }
}

// A AJOUTER :
// -  -r reset address
// -  -i start debug
// -  -t generate trace file
// -  -m memory size
// -  


fn show_help(){
    let contents = fs::read_to_string("../res/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}