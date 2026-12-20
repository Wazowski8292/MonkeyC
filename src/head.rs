pub mod import;
mod resolve_checks;

pub use import::{FileHeader, FileLoader, normalize_path};

use crate::code_generator::generate_assembly;
use crate::error_handler;
use crate::parse::flags::Flags;
use crate::parse::parser::{Block, parse_text};
use crate::semantic_analyzer::{analyze_for_header, analyze_semantically};
use crate::three_address_code::generate_three_address_code;
use crate::write_asm::{assemble_and_link, delete_asm_files, write_asm};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;

pub struct Head {
    flags: Vec<Flags>,
}

impl Head {
    pub fn new(flags: Vec<Flags>) -> Self {
        Self {
            flags,
        }
    }

    pub fn compile(&mut self, file_name: String) {
        let entry_file = normalize_path(&file_name);
        error_handler::with_handler(|h| h.clear());

        let mut loader = FileLoader::new();
        let mut parsed_files: HashMap<String, Vec<Block>> = HashMap::new();
        let mut queued: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        let mut has_error = false;

        queued.insert(entry_file.clone());
        queue.push_back(entry_file.clone());

        // Phase 1: parse and analyze every reachable file using only its own contents.
        while let Some(current_file) = queue.pop_front() {
            let parsed_text = parse_text(&current_file, self.flags.contains(&Flags::DebugParser));
            let (blocks, file_str) = match parsed_text {
                Ok(res) => res,
                Err(msg) => {
                    println!("{}", msg);
                    has_error = true;
                    continue;
                }
            };

            error_handler::with_handler(|h| {
                h.set_source(current_file.clone(), file_str);
                h.set_suppressed(true);
            });
            let header = analyze_for_header(blocks.clone(), current_file.clone());
            error_handler::with_handler(|h| h.set_suppressed(false));

            parsed_files.insert(current_file.clone(), blocks);

            for inc in &header.modules_needed {
                let norm_dep = normalize_path(&inc.file);
                if !loader.validate_dependency(&norm_dep, &current_file, inc.line, inc.column) {
                    has_error = true;
                    continue;
                }

                // `queued` ensures circular includes (A -> B -> A) terminate without recursion.
                if queued.insert(norm_dep.clone()) {
                    queue.push_back(norm_dep);
                }
            }

            loader.store_file(header);
        }

        // Phase 2: build module symbol index once and resolve all pending checks for all files.
        let headers: Vec<FileHeader> = loader.headers().to_vec();
        let module_symbols = resolve_checks::build_module_symbols(&headers);
        let public_tables = resolve_checks::build_public_table_map(&headers);
        resolve_checks::validate_pending_checks(&headers, &module_symbols);

        let mut resolved_headers: Vec<FileHeader> = Vec::with_capacity(headers.len());
        for header in &headers {
            let Some(blocks) = parsed_files.remove(&header.file_name) else {
                continue;
            };
            let is_entry = header.file_name == entry_file;
            let resolved = analyze_semantically(
                blocks,
                header.file_name.clone(),
                self.flags.contains(&Flags::DebugSemanticAnalyzer),
                is_entry,
                &public_tables,
            );
            resolved_headers.push(resolved);
        }

        resolve_checks::check_struct_cycles(&resolved_headers, &headers);

        let has_diag_err =
            Self::print_errors_and_warnings(self.flags.contains(&Flags::NoWarnings), self.flags.contains(&Flags::StrictWarnings));
        if has_error || has_diag_err {
            return;
        }

        // Phase 3: generate TAC, assembly, and link only after every header exists and passes Phase 2.
        let mut asm_files = Vec::new();
        for header in resolved_headers {
            let is_entry = header.file_name == entry_file;
            let (tac, exports, imports) =
                generate_three_address_code(header.table_type, header.file_name.clone(), self.flags.contains(&Flags::DebugTac));
            let asm = generate_assembly(tac, exports, imports, is_entry);
            let asm_path = Path::new(&header.file_name).with_extension("asm").to_string_lossy().into_owned();
            write_asm(&asm_path, &asm);
            if !asm_files.contains(&asm_path) {
                asm_files.push(asm_path);
            }
        }

        if !asm_files.is_empty() {
            let bin_path = Path::new(&entry_file).with_extension("").to_string_lossy().into_owned();
            let specified_links = self.flags.iter().find_map(|flag| match flag {
                Flags::IncludeObj(links) => Some(links),
                _ => None,
            });
            let _ = assemble_and_link(&asm_files, &bin_path, specified_links.cloned());
        }
        if !self.flags.contains(&Flags::KeepAsm) && !asm_files.is_empty() {
            delete_asm_files(&asm_files);
        }
    }

    fn print_errors_and_warnings(no_warnings: bool, compile_without_warngins: bool) -> bool {
        let mut blocked = false;
        if !no_warnings && error_handler::with_handler(|h| h.has_warnings()) {
            error_handler::with_handler(|h| h.print_all_warnings());
            blocked |= compile_without_warngins;
        }
        if error_handler::with_handler(|h| h.has_errors()) {
            error_handler::with_handler(|h| h.print_all_errors());
            blocked = true;
        }

        blocked
    }
}
