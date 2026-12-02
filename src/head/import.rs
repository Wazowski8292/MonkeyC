use crate::report;
use crate::semantic_analyzer::TableTypes;
use crate::variable_types::Include;
use std::fs;

#[derive(Clone, Debug)]
pub struct FileHeader {
    pub file_name: String,
    pub public_modules: Vec<TableTypes>,
    pub modules_needed: Vec<Include>,
    pub table_type: Vec<TableTypes>,
}

impl FileHeader {
    pub fn new(file_name: String) -> Self {
        Self {
            file_name,
            public_modules: vec![],
            modules_needed: vec![],
            table_type: vec![],
        }
    }
}

pub struct FileLoader {
    token_cache: Vec<FileHeader>,
}

impl FileLoader {
    pub fn new() -> Self {
        Self { token_cache: vec![] }
    }

    fn check_file_type(file_name: &str) -> bool {
        file_name.ends_with(".MC")
    }

    fn check_file_exists(file_name: &str) -> bool {
        fs::exists(file_name).unwrap_or(false)
    }

    pub fn check_file_already_handled(&self, file_name: &str) -> bool {
        self.token_cache.iter().any(|header| header.file_name == file_name)
    }

    pub fn store_file(&mut self, header: FileHeader) {
        if let Some(existing) = self.token_cache.iter_mut().find(|h| h.file_name == header.file_name) {
            *existing = header;
        } else {
            self.token_cache.push(header);
        }
    }

    pub fn validate_dependency(&self, file_name: &str, header_name: &str, line: usize, col: usize) -> bool {
        if !Self::check_file_type(file_name) {
            report!(
                header_name.to_string(),
                crate::error_handler::error_codes::ErrorCodes::FileNotMonkeyC,
                line,
                col,
                "Tried including '{}' which is not a Monkey C file",
                file_name
            );
            return false;
        }

        if !Self::check_file_exists(file_name) {
            report!(
                header_name.to_string(),
                crate::error_handler::error_codes::ErrorCodes::FileNotFound,
                line,
                col,
                "Tried including '{}' which doesn't exist",
                file_name
            );
            return false;
        }

        true
    }

    pub fn get_dependency(&self, file_name: &str) -> Option<FileHeader> {
        self.token_cache.iter().find(|dependency| dependency.file_name == file_name).cloned()
    }

    pub fn get_public_modules(&self, file_name: &str) -> Option<Vec<TableTypes>> {
        self.token_cache
            .iter()
            .find(|dependency| dependency.file_name == file_name)
            .map(|header| header.public_modules.clone())
    }

    pub fn _print_table(&self) {
        println!("{:#?}", self.token_cache);
    }
}
