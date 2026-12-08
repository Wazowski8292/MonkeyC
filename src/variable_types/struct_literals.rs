use super::variable::{Modifire, Types};
use crate::semantic_analyzer::{TableTypes, TokenType};

#[derive(Debug, PartialEq, Clone)]
pub struct StructLiteral {
    pub name: String,
    pub arguments: Vec<TableTypes>,
    pub functions: Vec<TableTypes>,
    pub modifire: Vec<Modifire>,
}

impl Types for StructLiteral {
    fn new(_: TokenType) -> Self {
        Self {
            name: "".to_string(),
            arguments: vec![],
            functions: vec![],
            modifire: vec![],
        }
    }

    fn add_arguments(&mut self, argument: String, _file_name: &str, _line: usize, _char_num: usize) {
        self.name = argument;
    }
}
