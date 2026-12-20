use crate::semantic_analyzer::TableTypes;
use crate::variable_types::Include;

use super::ThreeAddressCodeGenerator;

impl ThreeAddressCodeGenerator {
    pub fn add_dependency(&mut self, inc: Include) {
        let dep_file = super::asm_module_name(&inc.file);
        if !self.dep_names.contains(&dep_file) {
            self.dep_names.push(dep_file.clone());
        }
        for module in &inc.modules {
            let import_name = format!("{}_{}", dep_file, module);
            if !self.imports.contains(&import_name) {
                self.imports.push(import_name);
            }
        }
        for imported in &inc.imported {
            match imported {
                TableTypes::Function(func) => {
                    if let Some(name) = &func.name {
                        let import_name = format!("{}_{}", dep_file, name);
                        if !self.imports.contains(&import_name) {
                            self.imports.push(import_name);
                        }
                    }
                }
                TableTypes::StructLiteral(struct_literal) => {
                    for method in struct_literal.functions.iter() {
                        let import_name =
                            format!("{}_{}.{}", dep_file, &struct_literal.name.clone(), method.get_name().unwrap_or_default());
                        if !self.imports.contains(&import_name) {
                            self.imports.push(import_name);
                        }
                    }

                    self.register_struct_fields(struct_literal);
                }
                _ => {}
            }
        }
    }
}
