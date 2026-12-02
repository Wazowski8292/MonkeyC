use super::{CodeGen, Slot};
use crate::three_address_code::{Tac, Type};

impl CodeGen {
    pub(super) fn add_epilogue(&mut self) {
        self.emit("    mov rsp, rbp");
        self.emit("    pop rbp");
        self.emit("    ret");
        self.emit("");
    }
    
    pub(super) fn add_get_return(&mut self, get_return: &Tac) {
        let t_offset = match self.get_or_alloc_slot(&get_return.clone().result.unwrap()) {
            Slot::Mem(off) => off,
            Slot::Const(_) | Slot::Data(_) => panic!("assignment target cannot be a constant"),
        };

        if Self::tac_is_float(get_return) {
            self.emit(&format!("    movss dword [rbp - {}], xmm0", t_offset));
        } else if Self::tac_is_double(get_return) {
            self.emit(&format!("    movsd qword [rbp - {}], xmm0", t_offset));
        } else {
            self.emit(&format!("    mov [rbp - {}], rax", t_offset));
        }
    }

    pub(super) fn add_return(&mut self, tac: &Tac) {
        let is_f32 = Self::tac_is_float(tac);
        let is_f64 = Self::tac_is_double(tac);

        if let Some(value) = &tac.result {
            self.add_variable(&Tac {
                tac_type: Type::Variable,
                arguments: tac.arguments.clone(),
                operator: tac.operator.clone(),
                result: tac.result.clone(),
                value_type: tac.value_type.clone(),
                is_ptr: tac.is_ptr,
                 
            });

            let slot = self.get_or_alloc_slot(value);
            if is_f32 {
                self.emit(&format!("    movss xmm0, dword {}", slot.to_asm_op()));
            } else if is_f64 {
                self.emit(&format!("    movsd xmm0, qword {}", slot.to_asm_op()));
            } else {
                self.emit(&format!("    mov rax, {}", slot.to_asm_op()));
            }
            self.emit("");
        }

        if self.current_fn == "main" {
            self.add_exit_syscall();
        } else {
            self.add_epilogue();
        }
    }
}