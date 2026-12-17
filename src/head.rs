pub mod import;

pub use import::{FileHeader, FileLoader};

use crate::code_generator::generate_assembly;
use crate::error_handler;
use crate::parse::flags::Flags;
use crate::parse::parser::parse_text;
use crate::semantic_analyzer::analyze_semantically;
use crate::three_address_code::generate_three_address_code;
use crate::write_asm::{assemble_and_link, delete_asm_files, write_asm};
use std::cell::RefCell;
use std::path::Path;

pub struct HeadState {
    pub loader: FileLoader,
    pub flags: Vec<Flags>,
    pub compiling: Vec<String>,
    pub asm_files: Vec<String>,
    pub has_error: bool,
}

impl HeadState {
    pub fn new() -> Self {
        Self {
            loader: FileLoader::new(),
            flags: vec![],
            compiling: vec![],
            asm_files: vec![],
            has_error: false,
        }
    }
}

thread_local! {
    static HEAD_STATE: RefCell<HeadState> = RefCell::new(HeadState::new());
}

/// Runs a closure with mutable access to the thread-local head compilation state.
pub fn with_head<R>(f: impl FnOnce(&mut HeadState) -> R) -> R {
    HEAD_STATE.with(|h| f(&mut h.borrow_mut()))
}

/// Sends a finished file's `FileHeader` to `Head` so dependents can query its public symbols.
#[macro_export]
macro_rules! send_to_head {
    ($header:expr) => {
        $crate::head::with_head(|h| {
            h.loader.store_file($header);
        })
    };
}

/// Fetches the public token table (`Option<Vec<TableTypes>>`) for `file_name` from `Head`.
#[macro_export]
macro_rules! get_public_table {
    ($file_name:expr) => {
        $crate::head::with_head(|h| h.loader.get_public_modules($file_name))
    };
}

/// Triggers immediate compilation of an included file through `Head`.
#[macro_export]
macro_rules! compile_include {
    ($caller_file:expr, $dep_file:expr, $line:expr, $col:expr) => {
        $crate::head::Head::compile_included_file($caller_file, $dep_file, $line, $col)
    };
}

pub struct Head {
    flags: Vec<Flags>,
}

impl Head {
    pub fn new(flags: Vec<Flags>) -> Self {
        with_head(|h| {
            h.loader = FileLoader::new();
            h.flags = flags.clone();
            h.compiling.clear();
            h.asm_files.clear();
            h.has_error = false;
        });
        Self {
            flags,
        }
    }

    pub fn compile(&mut self, file_name: String) {
        with_head(|h| {
            h.loader = FileLoader::new();
            h.flags = self.flags.clone();
            h.compiling.clear();
            h.asm_files.clear();
            h.has_error = false;
        });
        let compiled = Self::compile_file(file_name.clone(), true);
        let (asm_files, has_error) = with_head(|h| (h.asm_files.clone(), h.has_error));
        if compiled && !has_error && !asm_files.is_empty() {
            let bin_path = Path::new(&file_name).with_extension("").to_string_lossy().into_owned();
            if !assemble_and_link(&asm_files, &bin_path) {
                with_head(|h| h.has_error = true);
            }
        }
        if !self.flags.contains(&Flags::KeepAsm) && !asm_files.is_empty() {
            delete_asm_files(&asm_files);
        }
    }

    pub fn compile_included_file(caller_file: String, dep_file: String, line: usize, col: usize) -> bool {
        let action = with_head(|h| {
            if h.loader.check_file_already_handled(&dep_file) || h.compiling.contains(&dep_file) {
                return Some(false);
            }
            if !h.loader.validate_dependency(&dep_file, &caller_file, line, col) {
                h.has_error = true;
                return None;
            }
            Some(true)
        });

        match action {
            Some(true) => Self::compile_file(dep_file, false),
            Some(false) => true,
            None => false,
        }
    }

    fn compile_file(file_name: String, is_entry: bool) -> bool {
        let flags = with_head(|h| {
            h.compiling.push(file_name.clone());
            h.flags.clone()
        });

        let parsed_text = parse_text(&file_name, flags.contains(&Flags::DebugParser));
        let (parsed_text, file_str) = match parsed_text {
            Ok(res) => res,
            Err(msg) => {
                println!("{}", msg);
                with_head(|h| {
                    h.compiling.retain(|f| f != &file_name);
                    h.has_error = true;
                });
                return false;
            }
        };

        error_handler::with_handler(|h| h.set_source(file_name.clone(), file_str));
        analyze_semantically(parsed_text, file_name.clone(), flags.contains(&Flags::DebugSemanticAnalyzer));

        let (type_table, dep_error) = with_head(|h| {
            h.compiling.retain(|f| f != &file_name);
            let table = h.loader.get_dependency(&file_name).map(|hdr| hdr.table_type).unwrap_or_default();
            (table, h.has_error)
        });

        if Self::print_errors_and_warnings(flags.contains(&Flags::NoWarnings), flags.contains(&Flags::StrictWarnings)) || dep_error {
            with_head(|h| h.has_error = true);
            return false;
        }

        let (tac, exports, imports) = generate_three_address_code(type_table, file_name.clone(), flags.contains(&Flags::DebugTac));
        let asm = generate_assembly(tac, exports, imports, is_entry);
        let asm_path = Path::new(&file_name).with_extension("asm").to_string_lossy().into_owned();
        write_asm(&asm_path, &asm);
        with_head(|h| {
            if !h.asm_files.contains(&asm_path) {
                h.asm_files.push(asm_path);
            }
        });

        true
    }

    fn print_errors_and_warnings(no_warnings: bool, compile_without_warngins: bool) -> bool {
        if !no_warnings && error_handler::with_handler(|h| h.has_warnings()) {
            error_handler::with_handler(|h| h.print_all_warnings());
            return compile_without_warngins;
        }
        if error_handler::with_handler(|h| h.has_errors()) {
            error_handler::with_handler(|h| h.print_all_errors());
            return true;
        }

        false
    }
}
