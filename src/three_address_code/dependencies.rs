use crate::variable_types::Include;
use crate::semantic_analyzer::TableTypes;

use super::ThreeAddressCodeGenerator;

impl ThreeAddressCodeGenerator {
    pub fn add_dependency(&mut self, inc: Include) {
        let dep_file = Self::strip_mc(&inc.file);
        for module in &inc.modules {
            let import_name = format!("{}_{}", dep_file, module);
            if !self.imports.contains(&import_name) {
                self.imports.push(import_name);
            }
        }
        println!("{:?}", inc.imported);
        for imported in &inc.imported {
            if let TableTypes::StructLiteral(struct_literal) = imported {
                for method in struct_literal.functions.iter() {
                    let import_name = format!("{}_{}.{}", dep_file, &struct_literal.name.clone(), method.get_name().unwrap_or_default());
                    if !self.imports.contains(&import_name) {
                        self.imports.push(import_name);
                    }
                }
                
                self.register_struct_fields(struct_literal);
            }
        }

    }
}
