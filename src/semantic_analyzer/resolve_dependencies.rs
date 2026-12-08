use super::{ResolveType, Scope, SemanticAnalyzer, TableTypes};
use crate::error_handler::error_codes::ErrorCodes;
use crate::parser::Word;
use crate::report;
use crate::variable_types::Function;
use std::path::Path;

impl SemanticAnalyzer {
    pub(super) fn module_stem(file_name: &str) -> &str {
        Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or(file_name)
    }

    pub(super) fn update_dependency_entry(&mut self, word: &Word) {
        let caller_file = self.file_name.clone();
        let line = word.line.unwrap_or(0);
        let col = word.char_num.unwrap_or(0);

        let Some(TableTypes::Dependencies(inc)) = self.active_table().last_mut() else {
            return;
        };

        if inc.file.is_empty() {
            return;
        }

        crate::compile_include!(caller_file.clone(), inc.file.clone(), line, col);
        if let Some(public_table) = crate::get_public_table!(&inc.file) {
            if let Some(sym) = inc.modules.last().cloned() {
                if let Some(entry) = public_table
                    .iter()
                        .find(|t| t.get_name().as_deref() == Some(sym.as_str()))
                {
                    inc.imported.push(entry.clone());
                } else {
                    report!(
                        caller_file,
                        ErrorCodes::UndefinedSymbol,
                        line,
                        col,
                        "{} is not defined, or it is not public, in the corresponding file: {}",
                        sym,
                        inc.file
                    );
                }
            } else {
                inc.imported.extend(public_table.iter().cloned());
            }
        } else {
            println!("DEBUG: no public table found for {}", inc.file);
        }

        let dep = inc.clone();
        if let Some(existing) = self.dependencies.iter_mut().find(|d| d.file == dep.file) {
            for m in dep.modules {
                if !existing.modules.contains(&m) {
                    existing.modules.push(m);
                }
            }
            for imp in dep.imported {
                if !existing.imported.contains(&imp) {
                    existing.imported.push(imp);
                }
            }
        } else {
            self.dependencies.push(dep);
        }
    }

    pub(super) fn rewrite_module_symbols(&mut self, words: &mut Vec<Word>) {
        if self.dependencies.is_empty() || words.is_empty() {
            return;
        }

        let mut i = 0;
        while i + 2 < words.len() {
            if words[i + 1].word == "::" && self.has_dependency_stem(&words[i].word) {
                let mod_name = words[i].word.clone();
                let symbol = words[i + 2].word.clone();

                if self.is_qualified_module_symbol(&mod_name, &symbol) {
                    self.qualified_imports.push((symbol.clone(), mod_name));
                    words[i] = Word {
                        word: symbol,
                        line: words[i + 2].line,
                        char_num: words[i + 2].char_num,
                    };
                    words.drain(i + 1..i + 3);
                } else {
                    words[i] = Word {
                        word: format!("{}::{}", mod_name, symbol),
                        line: words[i + 2].line,
                        char_num: words[i + 2].char_num,
                    };
                    words.drain(i + 1..i + 3);
                }
            } else {
                i += 1;
            }
        }
    }

    pub(super) fn has_dependency_stem(&self, mod_name: &str) -> bool {
        self.dependencies.iter().any(|dep| Self::module_stem(&dep.file) == mod_name)
    }

    pub(super) fn is_qualified_module_symbol(&self, mod_name: &str, symbol: &str) -> bool {
        self.dependencies.iter().any(|dep| {
            Self::module_stem(&dep.file) == mod_name
                && dep.modules.iter().any(|m| m == symbol)
                && dep.imported.iter().any(|t| t.get_name().as_deref() == Some(symbol))
        })
    }

    pub(super) fn resolve_in_dependency(&self, mod_name: &str, symbol: &str) -> Option<(usize, Scope, ResolveType)> {
        for (dep_idx, dep) in self.dependencies.iter().enumerate() {
            if Self::module_stem(&dep.file) == mod_name && (dep.modules.iter().any(|m| m == symbol) || dep.every_module) {
                println!("Found imported module {} for symbol {}; {:?}", mod_name, symbol, dep.imported);

                if let Some(res) = Self::find_in_imported(&dep.imported, dep_idx, symbol) {
                    println!("Found imported module {} for symbol {}; {:?}", mod_name, symbol, dep.imported);
                    return Some(res);
                }
            }
        }
        None
    }

    pub(super) fn find_in_imported(imported: &[TableTypes], dep_idx: usize, symbol: &str) -> Option<(usize, Scope, ResolveType)> {
        imported.iter().enumerate().find_map(|(idx, entry)| match entry {
            TableTypes::StructLiteral(s) if s.name == symbol => Some((idx, Scope::Imported(dep_idx), ResolveType::Struct)),
            TableTypes::Function(f) if f.name.as_deref() == Some(symbol) => Some((idx, Scope::Imported(dep_idx), ResolveType::Function)),
            _ => None,
        })
    }

    pub(super) fn find_struct_literal(&self, name: &str) -> Option<&TableTypes> {
        self.find_struct_literal_with_hint(name, false).map(|(entry, _)| entry)
    }

    pub(super) fn find_struct_literal_with_hint(&self, name: &str, prefer_imported: bool) -> Option<(&TableTypes, &str)> {
        let find_local = || {
            self.table
                .iter()
                .find(|t| matches!(t, TableTypes::StructLiteral(s) if s.name == name))
                .map(|t| (t, Self::module_stem(&self.file_name)))
        };
        let find_imported = || {
            self.dependencies.iter().find_map(|dep| {
                dep.imported
                    .iter()
                    .find(|t| matches!(t, TableTypes::StructLiteral(s) if s.name == name))
                    .map(|t| (t, Self::module_stem(&dep.file)))
            })
        };

        if prefer_imported {
            find_imported().or_else(find_local)
        } else {
            find_local().or_else(find_imported)
        }
    }

    pub(super) fn lookup_function(&self, fc_name: &str, fc_scope: Scope, fc_target: usize) -> Option<(&Function, bool)> {
        if let Scope::Imported(dep_idx) = fc_scope {
            return self
                .dependencies
                .get(dep_idx)
                .and_then(|dep| dep.imported.get(fc_target))
                .and_then(|t| if let TableTypes::Function(f) = t { Some((f, false)) } else { None });
        }

        let (table, is_method) = self.callee_table(fc_name);
        match table.get(fc_target) {
            Some(TableTypes::Function(f)) => Some((f, is_method)),
            _ => None,
        }
    }
}
