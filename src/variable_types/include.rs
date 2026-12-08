use super::variable::Types;
use crate::semantic_analyzer::{TableTypes, TokenType};
use crate::report;
use crate::error_handler::error_codes::ErrorCodes;

#[derive(Debug, PartialEq, Clone)]
pub struct Include {
    pub file: String,
    pub modules: Vec<String>,
    pub every_module: bool,
    pub imported: Vec<TableTypes>,
}

impl Types for Include {
    fn new(_: TokenType) -> Self {
        Self {
            file: String::new(),
            modules: vec![],
            every_module: true,
            imported: vec![],
        }
    }

    fn add_arguments(&mut self, argument: String, file_name: &str, line: usize, char_num: usize) {
        if self.file.is_empty() {
            self.file = argument;
        } else {
            if self.every_module {
                report!(
                    file_name.to_string(),
                    ErrorCodes::TriedToEspecifyModuleWithoutImport,
                    line,
                    char_num,
                    "Tried to specify module '{}' without 'import'",
                    argument
                );
                return;
            }
            self.modules.push(argument);
        }
    }
}
