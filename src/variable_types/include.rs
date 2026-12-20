use super::variable::Types;
use crate::error_handler::error_codes::ErrorCodes;
use crate::report;
use crate::semantic_analyzer::{TableTypes, TokenType};

#[derive(Debug, PartialEq, Clone)]
pub struct Include {
    pub file: String,
    pub modules: Vec<String>,
    pub every_module: bool,
    pub imported: Vec<TableTypes>,
    pub line: usize,
    pub column: usize,
}

impl Types for Include {
    fn new(_: TokenType) -> Self {
        Self {
            file: String::new(),
            modules: vec![],
            every_module: true,
            imported: vec![],
            line: 0,
            column: 0,
        }
    }

    fn add_arguments(&mut self, argument: String, file_name: &str, line: usize, char_num: usize) {
        if self.file.is_empty() {
            self.file = argument;
            self.line = line;
            self.column = char_num;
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

#[derive(Debug, PartialEq, Clone)]
pub struct PendingCheck {
    pub file: String,
    pub module: String,
    pub symbol: String,
    pub line: usize,
    pub column: usize,
}
