use super::{ARG_REGS, CodeGen, FP_ARG_REGS};
use crate::semantic_analyzer::TokenType;
use crate::three_address_code::Tac;

impl CodeGen {
    pub(super) fn add_function(&mut self, function: &Tac) {
        let name = function.arguments.get(0).map(String::as_str).unwrap_or("?");
        let memory_alloc = function.arguments.get(1).map(String::as_str).unwrap_or("?");
        self.current_fn = name.to_string();

        if name == "main" {
            self.emit("main:");
        } else {
            self.emit(&format!("{}:", name));
        }

        self.emit("    push rbp");
        self.emit("    mov rbp, rsp");
        self.emit(&format!("    sub rsp, {}", memory_alloc));
        self.emit("");
    }

    pub(super) fn add_param(&mut self, param: &Tac) {
        let param_name = param.arguments.get(0).map(String::as_str).unwrap_or("?");
        let param_type = param.value_type.clone().unwrap_or(TokenType::Int);
        let is_ptr = param.is_ptr;

        self.offset -= 8;
        let offset = self.offset;
        self.slot_map.insert(param_name.to_string(), (offset, param_type.clone(), is_ptr));

        let is_f32 = matches!(param_type.clone(), TokenType::Float) && !is_ptr;
        let is_f64 = matches!(param_type.clone(), TokenType::Double) && !is_ptr;

        if is_f32 {
            if self.param_fp_idx < FP_ARG_REGS.len() {
                self.emit(&format!("    movss dword [rbp - {}], {}", -offset, FP_ARG_REGS[self.param_fp_idx]));
                self.param_fp_idx += 1;
            }
        } else if is_f64 {
            if self.param_fp_idx < FP_ARG_REGS.len() {
                self.emit(&format!("    movsd qword [rbp - {}], {}", -offset, FP_ARG_REGS[self.param_fp_idx]));
                self.param_fp_idx += 1;
            }
        } else {
            if self.param_int_idx < ARG_REGS.len() {
                self.emit(&format!("    mov [rbp - {}], {}", -offset, ARG_REGS[self.param_int_idx]));
                self.param_int_idx += 1;
            }
        }
    }

    pub(super) fn add_exit_syscall(&mut self) {
        self.emit("    ; exit main");
        self.emit("    mov rax, 0");
        self.emit("    mov rsp, rbp");
        self.emit("    pop rbp");
        self.emit("    ret");
        self.emit("");
    }
}
