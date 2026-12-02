use super::variable::Types;
use crate::semantic_analyzer::{TableTypes, TokenType};

#[derive(Debug, PartialEq, Clone)]
pub struct Include {
    pub file: String,
    pub modules: Vec<String>,
    pub imported: Vec<TableTypes>,
}

impl Types for Include {
    fn new(_: TokenType) -> Self {
        Self {
            file: String::new(),
            modules: vec![],
            imported: vec![],
        }
    }

    fn add_arguments(&mut self, argument: String) {
        if self.file.is_empty() {
            self.file = argument;
        } else {
            self.modules.push(argument);
        }
    }
}
