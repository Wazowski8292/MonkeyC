use crate::report;
use crate::semantic_analyzer::TableTypes;
use crate::variable_types::{Include, PendingCheck};
use std::fs;
use std::path::{Component, Path};

pub fn normalize_path(file_name: &str) -> String {
    let normalized = file_name.replace('\\', "/");
    let mut parts: Vec<String> = Vec::new();
    let is_abs = normalized.starts_with('/');

    for comp in Path::new(&normalized).components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if let Some(last) = parts.last() {
                    if last != ".." {
                        parts.pop();
                        continue;
                    }
                }
                if !is_abs {
                    parts.push("..".to_string());
                }
            }
            Component::Normal(os) => parts.push(os.to_string_lossy().into_owned()),
            Component::RootDir | Component::Prefix(_) => {}
        }
    }

    let joined = parts.join("/");
    if is_abs { format!("/{}", joined) } else { joined }
}

#[derive(Clone, Debug)]
pub struct FileHeader {
    pub file_name: String,
    pub public_modules: Vec<TableTypes>,
    pub modules_needed: Vec<Include>,
    pub pending_checks: Vec<PendingCheck>,
    pub table_type: Vec<TableTypes>,
}

impl FileHeader {
    pub fn new(file_name: String) -> Self {
        Self {
            file_name,
            public_modules: vec![],
            modules_needed: vec![],
            pending_checks: vec![],
            table_type: vec![],
        }
    }
}

pub struct FileLoader {
    token_cache: Vec<FileHeader>,
}

impl FileLoader {
    pub fn new() -> Self {
        Self {
            token_cache: vec![],
        }
    }

    fn check_file_type(file_name: &str) -> bool {
        file_name.ends_with(".MC")
    }

    fn check_file_exists(file_name: &str) -> bool {
        fs::exists(file_name).unwrap_or(false)
    }

    pub fn check_file_already_handled(&self, file_name: &str) -> bool {
        let norm = normalize_path(file_name);
        self.token_cache.iter().any(|header| normalize_path(&header.file_name) == norm)
    }

    pub fn store_file(&mut self, mut header: FileHeader) {
        header.file_name = normalize_path(&header.file_name);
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
        let norm = normalize_path(file_name);
        self.token_cache.iter().find(|dependency| dependency.file_name == norm).cloned()
    }

    pub fn get_public_modules(&self, file_name: &str) -> Option<Vec<TableTypes>> {
        let norm = normalize_path(file_name);
        self.token_cache.iter().find(|dependency| dependency.file_name == norm).map(|header| header.public_modules.clone())
    }

    pub fn headers(&self) -> &[FileHeader] {
        &self.token_cache
    }

    pub fn headers_mut(&mut self) -> &mut [FileHeader] {
        &mut self.token_cache
    }

    pub fn _print_table(&self) {
        println!("{:#?}", self.token_cache);
    }
}
