use super::{ARG_REGS, CodeGen, FP_ARG_REGS, Slot};
use crate::enbeded_funcs::FUNCTIONS;
use crate::three_address_code::Tac;

impl CodeGen {
    fn tac_is_pointer(name: &str) -> bool {
        name.starts_with("*")
    }

    fn tac_is_reference(name: &str) -> bool {
        name.starts_with("&")
    }

    pub(super) fn add_function_call(&mut self, call: &Tac) {
        let name = call.arguments.get(0).map(String::as_str).unwrap_or("?");
        let arg_names: Vec<String> = call.arguments.iter().skip(1).cloned().collect();

        let mut int_i = 0;
        let mut fp_i = 0;

        for arg_name in arg_names.iter() {
            if Self::tac_is_pointer(arg_name) {
                let real_name = &arg_name[1..];
                let slot = self.get_or_alloc_slot(real_name);
                self.emit(&format!("    mov rax, {}", slot.to_asm_op()));
                self.emit("    mov rax, [rax]");
                if int_i < ARG_REGS.len() {
                    self.emit(&format!("    mov {}, rax", ARG_REGS[int_i]));
                    int_i += 1;
                }
                continue;
            } else if Self::tac_is_reference(arg_name) {
                let real_name = &arg_name[1..];
                let slot = self.get_or_alloc_slot(real_name);
                if let Slot::Mem(off) = slot {
                    self.emit(&format!("    lea rax, [rbp - {}]", off));
                    if int_i < ARG_REGS.len() {
                        self.emit(&format!("    mov {}, rax", ARG_REGS[int_i]));
                        int_i += 1;
                    }
                }
                continue;
            }

            let slot = self.get_or_alloc_slot(arg_name);
            let is_f32 = self.is_float_operand(arg_name, None);
            let is_f64 = self.is_double_operand(arg_name, None);

            if is_f32 {
                if fp_i < FP_ARG_REGS.len() {
                    self.emit(&format!("    movss {}, dword {}", FP_ARG_REGS[fp_i], slot.to_asm_op()));
                    fp_i += 1;
                }
            } else if is_f64 {
                if fp_i < FP_ARG_REGS.len() {
                    self.emit(&format!("    movsd {}, qword {}", FP_ARG_REGS[fp_i], slot.to_asm_op()));
                    fp_i += 1;
                }
            } else {
                if int_i < ARG_REGS.len() {
                    self.emit(&format!("    mov {}, {}", ARG_REGS[int_i], slot.to_asm_op()));
                    int_i += 1;
                }
            }
        }

        self.emit(&format!("    call {}", name));
        self.emit("");

        self.add_enbeded_func(name.to_string())
    }

    fn add_enbeded_func(&mut self, name: String) {
        if self.added_embedded_names.contains(&name) {
            return;
        }
        for func in FUNCTIONS.iter() {
            if func.name == name {
                self.added_embedded_names.push(name.clone());
                let mut current_line: String = Default::default();
                let mut counter = 0;

                for line in func.function.chars() {
                    current_line.push(line.clone());

                    if line == '\n' {
                        if counter == 0 {
                            counter = 1;
                        } else {
                            self.enbeded_funcs.push(current_line.clone());
                            current_line.clear();
                            counter = 0;
                        }
                    }
                }
                return;
            }
        }
    }
}
