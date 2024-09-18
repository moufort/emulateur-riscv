
mod binary_file;
mod decode_riscv;

fn main() {
    binary_file::manipulate_bits();
    decode_riscv::run();
}

