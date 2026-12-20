use super::{ResolveType, Scope, SemanticAnalyzer, TableTypes};
use crate::error_handler::error_codes::ErrorCodes;
use crate::head::normalize_path;
use crate::parse::parser::Word;
use crate::report;
use crate::variable_types::{Function, PendingCheck};

pub(crate) fn asm_module_name(file_name: &str) -> String {
    let stem = SemanticAnalyzer::module_stem(file_name);
    stem.trim_start_matches("./")
        .trim_start_matches(".\\")
        .replace(['/', '\\'], "_")
}

impl SemanticAnalyzer {
    pub(super) fn module_stem(file_name: &str) -> &str {
        match file_name.rfind('.') {
            Some(i) if i > 0 => &file_name[..i],
            _ => file_name,
        }
    }

    fn split_ptr_prefix(word: &str) -> (&str, &str) {
        if let Some(rest) = word.strip_prefix('*') {
            ("*", rest)
        } else if let Some(rest) = word.strip_prefix('&') {
            ("&", rest)
        } else {
            ("", word)
        }
    }

    pub(super) fn update_dependency_entry(&mut self, word: &Word) {
        let caller_file = self.file_name.clone();
        let line = word.line.unwrap_or(0);
        let col = word.char_num.unwrap_or(0);

        let is_header_pass = self.is_header_pass;
        let resolved_table = if is_header_pass {
            None
        } else {
            let file_key = match self.active_table_ref().last() {
                Some(TableTypes::Dependencies(inc)) => normalize_path(&inc.file),
                _ => return,
            };
            self.resolved_headers.as_ref().and_then(|map| map.get(&file_key)).cloned()
        };

        let mut new_pending: Option<PendingCheck> = None;
        let dep_snapshot = {
            let Some(TableTypes::Dependencies(inc)) = self.active_table().last_mut() else {
                return;
            };

            if inc.file.is_empty() {
                return;
            }
            inc.file = normalize_path(&inc.file);

            if is_header_pass {
                if !inc.every_module && word.word != inc.file {
                    if let Some(sym) = inc.modules.last().cloned() {
                        new_pending = Some(PendingCheck {
                            file: caller_file,
                            module: Self::module_stem(&inc.file).to_string(),
                            symbol: sym,
                            line,
                            column: col,
                        });
                    }
                }
            } else if let Some(public_table) = resolved_table {
                if let Some(sym) = inc.modules.last().cloned() {
                    if let Some(entry) = public_table.iter().find(|t| t.get_name().as_deref() == Some(sym.as_str())) {
                        if !inc.imported.contains(entry) {
                            inc.imported.push(entry.clone());
                        }
                    }
                } else {
                    for entry in public_table {
                        if !inc.imported.contains(&entry) {
                            inc.imported.push(entry);
                        }
                    }
                }
            }

            inc.clone()
        };

        if let Some(check) = new_pending {
            self.pending_checks.push(check);
        }

        if let Some(existing) = self.dependencies.iter_mut().find(|d| d.file == dep_snapshot.file) {
            for m in dep_snapshot.modules {
                if !existing.modules.contains(&m) {
                    existing.modules.push(m);
                }
            }
            for imp in dep_snapshot.imported {
                if !existing.imported.contains(&imp) {
                    existing.imported.push(imp);
                }
            }
        } else {
            self.dependencies.push(dep_snapshot);
        }
    }

    pub(super) fn rewrite_module_symbols(&mut self, words: &mut Vec<Word>) {
        if words.is_empty() {
            return;
        }

        let mut i = 0;
        while i + 2 < words.len() {
            if words[i + 1].word == "::" {
                let (prefix, mod_name_ref) = Self::split_ptr_prefix(&words[i].word);
                let prefix = prefix.to_string();
                let mod_name = mod_name_ref.to_string();
                let symbol = words[i + 2].word.clone();
                let line = words[i + 2].line.unwrap_or(0);
                let col = words[i + 2].char_num.unwrap_or(0);

                if mod_name == "self" {
                    i += 1;
                    continue;
                }

                if self.has_dependency_stem(&mod_name) {
                    if self.is_header_pass {
                        self.pending_checks.push(PendingCheck {
                            file: self.file_name.clone(),
                            module: mod_name.clone(),
                            symbol: symbol.clone(),
                            line,
                            column: col,
                        });
                        self.qualified_imports.push((symbol.clone(), mod_name));
                        words[i] = Word {
                            word: format!("{}{}", prefix, symbol),
                            line: words[i + 2].line,
                            char_num: words[i + 2].char_num,
                        };
                        words.drain(i + 1..i + 3);
                        continue;
                    }

                    if self.is_qualified_module_symbol(&mod_name, &symbol) {
                        self.qualified_imports.push((symbol.clone(), mod_name));
                        words[i] = Word {
                            word: format!("{}{}", prefix, symbol),
                            line: words[i + 2].line,
                            char_num: words[i + 2].char_num,
                        };
                        words.drain(i + 1..i + 3);
                        continue;
                    } else {
                        words[i] = Word {
                            word: format!("{}{}::{}", prefix, mod_name, symbol),
                            line: words[i + 2].line,
                            char_num: words[i + 2].char_num,
                        };
                        words.drain(i + 1..i + 3);
                        continue;
                    }
                } else if !self.is_header_pass && !self.is_local_symbol(&mod_name) {
                    // Check whether this could be a reference to an un-included module.
                    report!(
                        self.file_name.clone(),
                        ErrorCodes::ModuleNotFound,
                        words[i].line.unwrap_or(0),
                        words[i].char_num.unwrap_or(0),
                        "Module '{}' not found",
                        mod_name
                    );
                }
            }
            i += 1;
        }
    }

    fn is_local_symbol(&mut self, name: &str) -> bool {
        Self::resolve_in_chain(name, &mut self.table, 0, self.max_nesting, self.defining_parameters)
            .or_else(|| self.resolve_in_parameters(name))
            .is_some()
    }

    pub(super) fn has_dependency_stem(&self, mod_name: &str) -> bool {
        self.dependencies.iter().any(|dep| Self::module_stem(&dep.file) == mod_name)
    }

    pub(super) fn is_qualified_module_symbol(&self, mod_name: &str, symbol: &str) -> bool {
        self.dependencies.iter().any(|dep| {
            Self::module_stem(&dep.file) == mod_name
                && (dep.modules.iter().any(|m| m == symbol) || dep.every_module)
                && dep.imported.iter().any(|t| t.get_name().as_deref() == Some(symbol))
        })
    }

    pub(super) fn resolve_in_dependency(&self, mod_name: &str, symbol: &str) -> Option<(usize, Scope, ResolveType)> {
        for (dep_idx, dep) in self.dependencies.iter().enumerate() {
            if Self::module_stem(&dep.file) == mod_name && (dep.modules.iter().any(|m| m == symbol) || dep.every_module) {
                if let Some(res) = Self::find_in_imported(&dep.imported, dep_idx, symbol) {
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
                let stem = Self::module_stem(&dep.file);
                let asm_stem = asm_module_name(&dep.file);
                let prefixed_match = name
                    .strip_prefix(stem)
                    .or_else(|| name.strip_prefix(&asm_stem))
                    .and_then(|rest| rest.strip_prefix('_'));

                dep.imported
                    .iter()
                    .find(|t| {
                        matches!(
                            t,
                            TableTypes::StructLiteral(s)
                                if s.name == name || prefixed_match.is_some_and(|struct_name| s.name == struct_name)
                        )
                    })
                    .map(|t| (t, stem))
            })
        };

        if prefer_imported {
            find_imported().or_else(find_local)
        } else {
            find_local().or_else(find_imported)
        }
    }

    pub(super) fn lookup_function(&self, fc_name: &str, fc_target: usize, fc_scope: Scope) -> Option<(&Function, bool)> {
        if let Scope::Imported(dep_idx) = fc_scope {
            return match self.dependencies.get(dep_idx).and_then(|d| d.imported.get(fc_target)) {
                Some(TableTypes::Function(f)) => Some((f, false)),
                _ => None,
            };
        }
        let (table, is_method) = self.callee_table(fc_name);
        match table.get(fc_target) {
            Some(TableTypes::Function(f)) => Some((f, is_method)),
            _ => None,
        }
    }
}
