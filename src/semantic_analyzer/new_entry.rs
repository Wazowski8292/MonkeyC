use super::{Entry, ResolveType, Scope, SemanticAnalyzer, TableTypes, TokenType};
use crate::report;
use crate::variable_types::{FunctionCall, Modifire, PointerType, Reasingment};

enum Member {
    Field(usize),
    Method(usize),
    Missing(String),
    Unresolved,
}

impl SemanticAnalyzer {
    pub fn handle_new_entry(&mut self, entry_info: Entry) {
        let token = entry_info.token.clone();
        let word = entry_info.word.clone();
        let index = entry_info.index.clone();

        if !TokenType::is_value(token.clone()) {
            self.add_entry(token.clone());
        } else if let Some(inst_name) = self.current_struct_init.clone() {
            self.add_struct_parameters(inst_name, entry_info);
        } else if index.is_some() {
            self.add_found_identificador(entry_info);
        } else {
            report!(
                self.file_name.clone(),
                crate::error_handler::error_codes::ErrorCodes::UndefinedSymbol,
                word.line.unwrap_or(0),
                word.char_num.unwrap_or(0),
                "Undefined symbol: {}",
                word.word,
            );
        }
    }

    fn add_entry(&mut self, token: TokenType) {
        let mut table_type: TableTypes = TableTypes::from_token(token.clone());
        match table_type {
            TableTypes::Variable(ref mut var) => {
                var.ptr = self.ptr_type.clone();
                var.modifire = self.modifires.clone();
                self.modifires.clear();
            }
            TableTypes::Reasingment(ref mut re) => {
                re.ptr = self.ptr_type.clone();
                re.modifire = self.modifires.clone();
                self.modifires.clear();
            }
            TableTypes::Function(ref mut func) => {
                func.modifire = self.modifires.clone();
                self.modifires.clear();
            }
            TableTypes::StructLiteral(ref mut sl) => {
                sl.modifire = self.modifires.clone();
                self.modifires.clear();
            }
            _ => {}
        }

        self.defining_fn |= token == TokenType::FnLiteral;

        self.active_table().push(table_type)
    }

    fn add_struct_parameters(&mut self, inst_name: String, entry_info: Entry) {
        let word = entry_info.word.clone();
        
        self.current_struct_init = None;
        self.set_value = false;

        let inst_index = Self::resolve_in_chain(&inst_name, &mut self.table, 0, self.max_nesting, self.defining_parameters)
            .or_else(|| self.resolve_in_parameters(&inst_name));

        let (target, scope) = inst_index.clone().map(|(i, s, _)| (i, s)).unwrap_or((0, Scope::Root));

        let struct_def = if inst_name == "self" {
            self.table
                .iter()
                .rev()
                .find(|t| matches!(t, TableTypes::StructLiteral(_)))
                .map(|t| (t, self.file_name.as_str()))
        } else {
            Self::struct_info_of(&self.table, &inst_name)
                .and_then(|(n, is_imported)| self.find_struct_literal_with_hint(&n, is_imported))
        };


        let mut struct_def_name = String::new();
        let mut struct_file = String::new();
        let member = match struct_def {
            Some((TableTypes::StructLiteral(s), file)) => {
                struct_def_name = s.name.clone();
                struct_file = file.to_string();
                if let Some(pos) =
                    s.arguments.iter().position(|a| matches!(a, TableTypes::Variable(v) if v.name.as_deref() == Some(word.word.as_str())))
                {
                    Member::Field(pos)
                } else if let Some(pos) = s
                    .functions
                    .iter()
                    .position(|f| matches!(f, TableTypes::Function(func) if func.name.as_deref() == Some(word.word.as_str())))
                {
                    Member::Method(pos)
                } else {
                    Member::Missing(s.name.clone())
                }
            }
            _ => Member::Unresolved,
        };

        match member {
            Member::Field(pos) => {
                let reasign = Reasingment {
                    target,
                    target_scope: scope,
                    parameters: None,
                    name: inst_name,
                    token_type: TokenType::Unknow,
                    ptr: self.ptr_type.clone(),
                    array_index: Some(pos.to_string()),
                    modifire: self.modifires.clone(),
                };

                self.modifires.clear();

                self.push_member_entry(TableTypes::Reasingment(reasign));
            }
            Member::Method(pos) => {
                let mut name: String = "".to_string();
                
                if Self::module_stem(&struct_file) == Self::module_stem(&self.file_name) {
                    name = format!("{}.{}", struct_def_name, &word.word.clone());
                } else {
                    name = format!("{}_{}.{}", struct_file, struct_def_name, &word.word.clone());
                }

                let reasingment = Reasingment {
                    target: target,
                    target_scope: scope,
                    parameters: None,
                    name: inst_name,
                    token_type: TokenType::StructDef(struct_def_name.clone()),
                    ptr: Some(PointerType::Reference),
                    array_index: None,
                    modifire: self.modifires.clone(),
                };

                self.modifires.clear();

                let call = FunctionCall {
                    target: pos,
                    parameters: Some(vec![TableTypes::Reasingment(reasingment)]),
                    name: name,
                    scope: Scope::Function,
                };
                self.push_member_entry(TableTypes::FunctionCall(call));
            }
            Member::Missing(struct_name) => {
                report!(
                    self.file_name.clone(),
                    crate::error_handler::error_codes::ErrorCodes::InvalidMemberAccess,
                    word.line.unwrap_or(0),
                    word.char_num.unwrap_or(0),
                    "'{}' is neither a field nor a method of struct '{}'",
                    word.word,
                    struct_name,
                );
            }
            Member::Unresolved => {
                self.check_member_on_non_struct(&inst_name, &word);

                let reasign = Reasingment {
                    target,
                    target_scope: scope,
                    parameters: None,
                    name: inst_name,
                    token_type: TokenType::Unknow,
                    ptr: self.ptr_type.clone(),
                    array_index: None,
                    modifire: self.modifires.clone(),
                };
                self.modifires.clear();

                self.push_member_entry(TableTypes::Reasingment(reasign));
                self.set_value = true;
            }
        }
    }

    fn struct_info_of(table: &Vec<TableTypes>, name: &str) -> Option<(String, bool)> {
        table.iter().rev().find_map(|entry| match entry {
            TableTypes::Variable(v) if v.name.as_deref() == Some(name) => match &v.token_type {
                TokenType::StructDef(s) => Some((s.clone(), v.modifire.contains(&Modifire::Imported))),
                _ => None,
            },
            TableTypes::Function(f) => {
                Self::struct_info_of(&f.table, name).or_else(|| f.parameters.as_ref().and_then(|p| Self::struct_info_of(p, name)))
            }
            TableTypes::Conditional(c) => Self::struct_info_of(&c.table, name),
            TableTypes::Loop(l) => Self::struct_info_of(&l.table, name),
            TableTypes::StructLiteral(s) => Self::struct_info_of(&s.functions, name),
            _ => None,
        })
    }

    fn add_found_identificador(&mut self, entry_info: Entry) {
        let word = entry_info.word.clone();
        let index = entry_info.index.clone();

        self.set_value = true;

        let (idx, scope, resolve_type) = index.expect("Error finding the index of the value to be reasign");

        if resolve_type == ResolveType::Function {
            let func_call = FunctionCall {
                target: idx,
                parameters: None,
                name: word.word,
                scope: scope,
            };
            self.active_table().push(TableTypes::FunctionCall(func_call));
        } else if resolve_type == ResolveType::Struct {
            if matches!(scope, Scope::Imported(_)) {
                self.modifires.push(Modifire::Imported);
            }
            self.add_entry(TokenType::StructDef(word.word));
        } else {
            let target_type = match scope {
                Scope::Root => self.table.get(idx),
                Scope::Function | Scope::Parameter => {
                    self.table.iter().rev().find_map(|t| if let TableTypes::Function(f) = t { f.table.get(idx) } else { None })
                }
                Scope::EnbedFunc | Scope::Imported(_) => unreachable!(),
            };

            let token_type = match target_type {
                Some(TableTypes::Variable(v)) => v.token_type.clone(),
                _ => TokenType::Unknow,
            };

            let (name, array_index) = match crate::variable_types::parse_array_syntax(&word.word) {
                Some((arr_name, idx_str)) => (arr_name, Some(idx_str)),
                None => (word.word, None),
            };

            let reasign = Reasingment {
                target: idx,
                target_scope: scope,
                parameters: None,
                name,
                token_type,
                ptr: self.ptr_type.clone(),
                array_index,
                modifire: self.modifires.clone(),
            };
            self.modifires.clear();

            self.active_table().push(TableTypes::Reasingment(reasign));
        }
    }
}
