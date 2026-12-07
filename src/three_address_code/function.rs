use super::{Tac, ThreeAddressCodeGenerator, Type};
use crate::semantic_analyzer::{TableTypes, Scope};
use crate::variable_types::{Function, FunctionCall, Modifire};

impl ThreeAddressCodeGenerator {
    pub fn add_function(&mut self, function: Function) {
        self.memory_alloc = 0;
        self.current_return_type = function.return_type.clone();

        let function_name = function.name.clone().unwrap_or_default();
        let tac = Tac {
            tac_type: Type::Function,
            result: None,
            arguments: vec![function_name.clone()],
            operator: None,
            value_type: None,
            is_ptr: false,
        };

        self.tac_table.push(tac);
        let function_def_index = self.tac_table.len() - 1;

        let params = function.parameters.clone().unwrap_or_default();
        let parameter_length = params.len();
        self.memory_alloc += parameter_length * 16;
        self.export_if_public(&function.modifire.clone(), &function_name);

        for parameter in params {
            let (param_name, param_type, is_ptr) = match &parameter {
                TableTypes::Variable(var) => (var.name.clone().unwrap_or_default(), Some(var.token_type.clone()), var.ptr.is_some()),
                _ => (Self::extract_operand(&parameter), None, false),
            };
            self.tac_table.push(Tac {
                tac_type: Type::Param,
                arguments: vec![param_name],
                operator: None,
                result: None,
                value_type: param_type,
                is_ptr,
                 
            });
        }

        self.generate(function.table.clone());

        self.tac_table[function_def_index].arguments.push(self.memory_alloc.to_string());

        if function.modifire.contains(&Modifire::Public) {
            println!("Adding public allias for function: {}", function_name);
            self.add_public_allias(function.clone(), parameter_length);
        } 
    }

    fn add_public_allias(&mut self, function: Function, parameter_length: usize) {
        let name = function.name.clone().unwrap_or_default();
        let function_name = format!("{}_{}", self.file_name.clone() , name);
        let tac = Tac {
            tac_type: Type::Function,
            result: None,
            arguments: vec![function_name.clone(), (parameter_length * 16).to_string()],
            operator: None,
            value_type: None,
            is_ptr: false,
        };

        self.tac_table.push(tac);
        let function_call = FunctionCall {
            name: name,
            parameters: function.parameters,
            target: 0,
            scope: Scope::Function
        };

        self.add_function_call(function_call);
    }
}