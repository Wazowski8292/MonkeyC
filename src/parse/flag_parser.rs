use super::flags::Flags;
use crate::error_handler::error_codes::ErrorCodes;
use crate::report;

struct FlagParser {
    included_flags: Vec<Flags>,
}

impl FlagParser {
    pub fn new() -> Self {
        Self {
            included_flags: vec![],
        }
    }

    pub fn parse(&mut self, arguments: Vec<String>) {
        for arg in arguments.iter().skip(1) {
            match Flags::from_string(arg) {
                Some(flag) => {
                    if !self.included_flags.contains(&flag) {
                        self.included_flags.push(flag.clone());
                    }

                    if flag == Flags::VerboseDebug {
                        for tmp_flag in Flags::DEBUG.iter() {
                            if !self.included_flags.contains(tmp_flag) {
                                self.included_flags.push(tmp_flag.clone());
                            }
                        }
                    }
                }
                _ => report!("".to_string(), ErrorCodes::UndefinedTag, 0, 0, "Undefined symbol: {arg}"),
            }
        }
    }

    pub fn get_flags(&self) -> Result<Vec<Flags>, String> {
        if self.included_flags.contains(&Flags::Help) {
            Self::help_print();
            return Err(String::new());
        }

        if self.included_flags.iter().any(|flag| matches!(flag, Flags::FileName(_))) {
            return Ok(self.included_flags.clone());
        }

        Err("No file was included".to_string())
    }

    fn help_print() {
        println!(
            "

            MonkeyC is a simple C style compiler (in the middle of c and c++, hopefully, and inspired in Rust)

            The tags are:

            -h or --help: This print out this text.

            ## Compiler

            ### Warnings

                -asm or --keep-asm: Keep the generated .asm files after assembling and linking.
                -nwar or --no-warnings: This eliminates all the possible warnings the compiler returns.
                -swar or --strict-warnings: This doesn't let you compile with warnings.


            ## Compiler development

                -dd or -v: This will do every debug print with 1 flag.
                -pd: This shows the output of the parser ones it has all ready proces the code.
                -sd: This shows the output of the semantic debuger and all of the vatiables when the process is finished.
                -td: This shows the output of the three address code generator.


            If you want some extra information or just want to look at the documentation you can read
            the readme and the docs folder or go to this link: https://github.com/Wazowski8292/MonkeyC

            "
        );
    }
}

pub fn parse_flags(arguments: Vec<String>) -> Result<Vec<Flags>, String> {
    let mut flag_parser = FlagParser::new();
    flag_parser.parse(arguments);
    flag_parser.get_flags()
}
