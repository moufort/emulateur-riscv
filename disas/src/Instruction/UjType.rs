#[derive(Debug)]
pub enum UjEncodeTypeInstruction {
    JAJ {},
}

impl UjEncodeTypeInstruction{

    pub fn get_line_String(bytes: u32) -> String {
        return String::from("jaj").to_string();
    }
}