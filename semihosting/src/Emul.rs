use std::fs;
use std::io::{stdin,stdout,Write};
use std::process::exit;

use crate::Instruction;
use crate::Cpu::Cpu;
use crate::Memory::Memory;

pub struct Emul{
    cpu: Cpu,
    memoire: Memory,
    trace_file: String,
}

impl Emul{

    pub fn init(reset_address: u32, memory_size: u32) -> Emul{
        return Self {
            cpu: Cpu::init(reset_address),
            memoire: Memory::init(memory_size),
            trace_file: String::from(""),
        };
    }

    pub fn load_file(&mut self, file_path: &String){
        let contents = fs::read(file_path).unwrap();
        let taille_a_copier = contents.len().min(self.memoire.capacity());
        self.memoire.set_slice_of_memory(0,taille_a_copier as u32, &contents);
    }

    pub fn get_tracefile(&self) -> String {
        return self.trace_file.clone();
    }

    pub fn decode_message(&self, bytes: u32, offset: u32) -> String{
        let opcode = bytes & 0b111_1111;
        match Instruction::instruction_line_string(bytes){
            Err(_err) => return String::from(&format!("instruction set error: invalid opcode: error value: 0x{:x} for {:08x} at offset {:08x}",opcode, bytes, offset)),
            Ok(response) => {
                return String::from(&format!("{:08x}: {response}", offset));
            }
        }
    }

    pub fn get_next_instruction(&mut self) -> Result<u32,String>{
        let slice = match self.memoire.get_slice_of_memory(self.cpu.get_pc(),self.cpu.get_pc()+4) {
            Err(err) => return Err(err),
            Ok(response) => response.try_into().unwrap(),
        };
        return Ok(u32::from_le_bytes(slice));
    }

    pub fn execute_next_instruction(&mut self) -> Result<(),String> {
        let instruc = match self.get_next_instruction() {
            Err(err) => return Err(err),
            Ok(response) => response,
        };
        self.trace_file.push_str(&self.decode_message(instruc,self.cpu.get_pc()));
        self.trace_file.push_str("\n");
        return Instruction::execute_line_String(instruc, &mut self.cpu, &mut self.memoire);
    }
    
    pub fn emu_loop(&mut self) {
        let end = loop {
            match self.execute_next_instruction(){
                Ok(_response) => self.cpu.incr_bytes_pc(),
                Err(error) => break error,
            };
        };
        if end != "end_of_file" {
            if end == "ebreak" && self.IsSemihosting(){
                match self.start_semi_hosting(){
                    Ok(()) => {
                        self.cpu.incr_bytes_pc();
                        self.emu_loop();
                    },
                    Err(err) => {
                        println!("{err}");
                        self.emu_step_by_step_loop();
                    },
                }
            }else{
                println!("{end}");
                self.emu_step_by_step_loop();
            }
        }
    }
    
    pub fn emu_step_by_step_loop(&mut self) {
        let mut next_instruc_decode = match self.get_next_instruction() {
            Ok(response) => self.decode_message(response,self.cpu.get_pc()),
            Err(error) => error,
        };

        let mut execution_exit;
        
        let end = loop {
            self.cpu.show_cpu();
            println!("{}",next_instruc_decode);
            match Emul::input_user_debug_command().as_str(){
                "step" => {
                    self.cpu.incr_bytes_pc();
                    next_instruc_decode = match self.get_next_instruction() {
                        Ok(response) => self.decode_message(response,self.cpu.get_pc()),
                        Err(error) => error,
                    };
                    execution_exit = match self.execute_next_instruction(){
                        Ok(response) => String::from("next instruction good"),
                        Err(error) => error,
                    };

                    if execution_exit == "ebreak" && self.IsSemihosting(){
                        match self.start_semi_hosting(){
                            Ok(()) => (),
                            Err(err) => {
                                println!("{err}");
                            },
                        }
                    }
                },
                "reset" => {self.cpu.reset_pc(); ()},
                "continue" => break "emu_loop",
                "exit" => break "",
                cmd if cmd.starts_with("x/") => {
                    // Analyse de la commande `x/COUNT ADDRESS`
                    let parts: Vec<&str> = cmd[2..].split_whitespace().collect();
                    if parts.len() == 2 {
                        if let (Ok(count), Ok(address)) = (parts[0].parse::<u32>(), parse_u32(parts[1])) {
                            for i in 0..count{
                                let memory_value = match self.memoire.read(address + i){
                                    Ok(response) => response as i8,
                                    Err(err) => break,
                                };
                                println!("{:x}",memory_value);
                            }
                        } else {
                            println!("Erreur : paramètres invalides pour la commande x/COUNT ADDRESS.");
                        }
                    } else {
                        println!("Usage : x/COUNT ADDRESS");
                    }
                },
                _ => (),
            };
        };
    
        if end == "emu_loop" {
            self.emu_loop();
        }
    }
    
    pub fn input_user_debug_command() -> String {
        let mut s=String::new();
        print!("Please enter some text: ");
        let _=stdout().flush();
        stdin().read_line(&mut s).expect("Did not enter a correct string");
        if let Some('\n')=s.chars().next_back() {
            s.pop();
        }
        if let Some('\r')=s.chars().next_back() {
            s.pop();
        }
        return s;
    }

    pub fn IsSemihosting(&mut self) -> bool{
        self.cpu.decr_bytes_pc();
        let mut instruc = match self.get_next_instruction() {
            Err(_err) => return false,
            Ok(response) => response,
        };
        let part1 = self.decode_message(instruc, 0) == "00000000: slli         x0, x0, 31    // 0x1f";
        self.cpu.incr_bytes_pc();
        self.cpu.incr_bytes_pc();
        instruc = match self.get_next_instruction() {
            Err(_err) => return false,
            Ok(response) => response,
        };
        self.cpu.decr_bytes_pc();
        let part2 = self.decode_message(instruc, 0) == "00000000: srai         x0, x0, 7    // 0x7";
        return part1 && part2
    }

    pub fn start_semi_hosting(&mut self) -> Result<(), String> {
        let mut x10_cpu_register = match self.cpu.get_regs_value_at(10){
            Ok(response) => response,
            Err(_err) => 0,
        };

        let mut x11_cpu_register = match self.cpu.get_regs_value_at(11){
            Ok(response) => response,
            Err(_err) => 0,
        };

        match x10_cpu_register {
            0x101 => {
                println!("All test pass");
                exit(0);
            },
            0x102 => {
                println!("Test {x11_cpu_register} didnt pass");
                exit(1);
            },
            0x03 => {
                let mut c = match  self.memoire.read(x11_cpu_register) {
                    Ok(response) => response,
                    Err(err) => {return Err(String::from("{err}"))},
                };
                self.memoire.write(0x4000004, c);
            },
            0x04 => {
                let mut c = match  self.memoire.read(x11_cpu_register) {
                    Ok(response) => response,
                    Err(err) => {return Err(String::from("{err}"))},
                };
    
                while c != 0{
                    self.memoire.write(0x4000004, c);
                    x11_cpu_register = x11_cpu_register + 1;
                    c = match  self.memoire.read(x11_cpu_register) {
                        Ok(response) => response,
                        Err(err) =>{ return Err(String::from("{err}"))},
                    };
                }
            },
            _ => return Err(String::from(format!("{} didn't recognize as semihosting call",x10_cpu_register))),
        }
        return Ok(());
    }
}

pub fn parse_u32(input: &str) -> Result<u32, std::num::ParseIntError> {
    if let Some(stripped) = input.strip_prefix("0x") {
        // Hexadécimal: parse avec base 16
        u32::from_str_radix(stripped, 16)
    } else {
        // Décimal: parse normalement
        input.parse::<u32>()
    }
}