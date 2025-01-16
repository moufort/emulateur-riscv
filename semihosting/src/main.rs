use std::env;
use std::fs;
use std::process::exit;
use std::str::FromStr;
use std::path::Path;

mod Emul;
mod Instruction;
mod Cpu;
mod Memory;

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Some(_) = args.iter().position(|x| *x == String::from("-h")) {
        show_help();
        exit(0);
    } // WORKING

    if let Some(_) = args.iter().position(|x| *x == String::from("--help")) {
        show_help2();
        exit(0);
    } // WORKING

    if let Some(_) = args.iter().position(|x| (*x == String::from("-V") || *x == String::from("--version"))) {
        println!("Version 0.1.0");
        exit(0);
    } // WORKING

    let mut memory_size = 512;
    if let Some(index) = args.iter().position(|x| (*x == String::from("-m") || *x == String::from("--mem-size"))) {
        match u32::from_str(&args[index + 1]){
            Ok(response) => memory_size = response,
            Err(err) => {println!("{} {}",&args[index + 1],err); exit(1)},
        };
    } // WORKING

    let mut reset_address = 0;
    if let Some(index) = args.iter().position(|x| (*x == String::from("-r") || *x == String::from("--reset-addr"))) {
        match parse_u32(&args[index + 1]){
            Ok(response) => reset_address = response,
            Err(err) => {println!("{} {}",&args[index + 1],err); exit(1)},
        };
    } // WORKING

    let mut emul = Emul::Emul::init(reset_address,memory_size);
    
    let file_path = &args[args.len() - 1];
    if Path::new(file_path).exists() {
        emul.load_file(file_path);
    }else{
        eprintln!("Le fichier {} n'existe pas", file_path);
        exit(1);
    }

    if let Some(_) = args.iter().position(|x| (*x == String::from("-i") || *x == String::from("--interactive"))) {
        emul.emu_step_by_step_loop();
    }else{
        emul.emu_loop();
    } // WORKING

    // if let Some(index) = args.iter().position(|x| (*x == String::from("-t") || *x == String::from("--trace-file"))) {
    //     if index + 1 >= args.len() {
    //         eprintln!("Il n'y a pas de fichier cible pour l'option -t");
    //         exit(1);
    //     }
    //     println!("{index}");
    //     println!("{}", args.len())
        // match fs::write(args[index + 1].clone(), emul.decode_memoire()){
        //     Ok(_) => (),
        //     Err(err) => {eprintln!("{} \n {}", args[index + 1],err);exit(1)},
        // }
    // }
}

fn show_help(){
    let contents = fs::read_to_string("../res/help_text/semihosting.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}

fn show_help2(){
    let contents = fs::read_to_string("../res/help_text/semihosting2.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}

fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
    if let Some(stripped) = input.strip_prefix("0x") {
        // Hexadécimal: parse avec base 16
        u32::from_str_radix(stripped, 16)
    } else {
        // Décimal: parse normalement
        input.parse::<u32>()
    }
}