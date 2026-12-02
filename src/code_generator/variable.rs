use super::{CodeGen, Slot};
use crate::three_address_code::{Operator, Tac};

impl CodeGen {
    fn code_gen_bin_op(&mut self, op: &str, a: Slot, b: Slot, t_offset: i32) {
        self.emit(&format!("    mov rax, {}", a.to_asm_op()));
        self.emit(&format!("    {} rax, {}", op, b.to_asm_op()));
        self.emit(&format!("    mov [rbp - {}], rax", t_offset));
        self.emit("");
    }

    fn code_gen_logical_op(&mut self, combine: &str, a: Slot, b: Slot, t_offset: i32) {
        self.emit(&format!("    mov rax, {}", a.to_asm_op()));
        self.emit("    test rax, rax");
        self.emit("    setne al");
        self.emit("    movzx rax, al");
        self.emit(&format!("    mov rcx, {}", b.to_asm_op()));
        self.emit("    test rcx, rcx");
        self.emit("    setne cl");
        self.emit("    movzx rcx, cl");
        self.emit(&format!("    {} rax, rcx", combine));
        self.emit(&format!("    mov [rbp - {}], rax", t_offset));
        self.emit("");
    }

    fn code_gen_f32_bin_op(&mut self, op: &str, a: Slot, b: Slot, t_offset: i32) {
        self.emit(&format!("    movss xmm0, dword {}", a.to_asm_op()));
        self.emit(&format!("    movss xmm1, dword {}", b.to_asm_op()));
        self.emit(&format!("    {} xmm0, xmm1", op));
        self.emit(&format!("    movss dword [rbp - {}], xmm0", t_offset));
        self.emit("");
    }

    fn code_gen_f32_copy(&mut self, a: Slot, t_offset: i32) {
        self.emit(&format!("    movss xmm0, dword {}", a.to_asm_op()));
        self.emit(&format!("    movss dword [rbp - {}], xmm0", t_offset));
        self.emit("");
    }

    fn code_gen_f64_bin_op(&mut self, op: &str, a: Slot, b: Slot, t_offset: i32) {
        self.emit(&format!("    movsd xmm0, qword {}", a.to_asm_op()));
        self.emit(&format!("    movsd xmm1, qword {}", b.to_asm_op()));
        self.emit(&format!("    {} xmm0, xmm1", op));
        self.emit(&format!("    movsd qword [rbp - {}], xmm0", t_offset));
        self.emit("");
    }
        
    fn code_gen_f64_copy(&mut self, a: Slot, t_offset: i32) {
        self.emit(&format!("    movsd xmm0, qword {}", a.to_asm_op()));
        self.emit(&format!("    movsd qword [rbp - {}], xmm0", t_offset));
        self.emit("");
    }
    
    pub(super) fn add_variable(&mut self, variable: &Tac) {
        let name = variable.clone().result.unwrap();
        let t_offset = match self.get_or_alloc_slot(&name) {
            Slot::Mem(off) => off,
            Slot::Const(_) => panic!("assignment target cannot be a constant"),
            Slot::Data(_) => panic!("assignment target cannot be a rodata label"),
        };

        let a_arg = &variable.arguments[0];
        let (a_tok, a_ptr) = self.get_slot_info(a_arg);

        let is_ptr = variable.is_ptr || a_ptr || self.get_slot_info(&name).1;
        let is_f32 = self.is_float_operand(a_arg, Some(variable));
        let is_f64 = self.is_double_operand(a_arg, Some(variable));

        let a_slot = self.get_or_alloc_slot(&variable.arguments[0]);

        self.slot_map.insert(name.to_string(), (-t_offset, a_tok, is_ptr));

        match &variable.operator {
            None => {
                if is_f32 {
                    self.code_gen_f32_copy(a_slot, t_offset);
                } else if is_f64 {
                    self.code_gen_f64_copy(a_slot, t_offset);
                } else {
                    self.code_gen_bin_copy(a_slot, t_offset);
                }
            }
            Some(Operator::LogicalAnd) => {
                let b_slot = self.get_or_alloc_slot(&variable.arguments[1]);
                self.code_gen_logical_op("and", a_slot, b_slot, t_offset);
            }
            Some(Operator::LogicalOr) => {
                let b_slot = self.get_or_alloc_slot(&variable.arguments[1]);
                self.code_gen_logical_op("or", a_slot, b_slot, t_offset);
            }
            Some(Operator::LogicalEquals) | Some(Operator::NotEquals) | Some(Operator::GreaterThan) | Some(Operator::LessThan) => {
                let b_slot = self.get_or_alloc_slot(&variable.arguments[1]);
                let is_fp = is_f32 || is_f64;
                if is_f32 {
                    self.emit(&format!("    movss xmm0, dword {}", a_slot.to_asm_op()));
                    self.emit(&format!("    ucomiss xmm0, dword {}", b_slot.to_asm_op()));
                } else if is_f64 {
                    self.emit(&format!("    movsd xmm0, qword {}", a_slot.to_asm_op()));
                    self.emit(&format!("    ucomisd xmm0, qword {}", b_slot.to_asm_op()));
                } else {
                    self.emit(&format!("    mov rax, {}", a_slot.to_asm_op()));
                    self.emit(&format!("    cmp rax, {}", b_slot.to_asm_op()));
                }

                let set_inst = match (variable.operator.as_ref().unwrap(), is_fp) {
                    (Operator::LogicalEquals, _) => "sete",
                    (Operator::NotEquals, _) => "setne",
                    (Operator::GreaterThan, false) => "setg",
                    (Operator::GreaterThan, true) => "seta",
                    (Operator::LessThan, false) => "setl",
                    (Operator::LessThan, true) => "setb",
                    _ => unreachable!(),
                };

                self.emit(&format!("    {} al", set_inst));
                self.emit("    movzx rax, al");
                self.emit(&format!("    mov [rbp - {}], rax", t_offset));
                self.emit("");
            }
            Some(op) => {
                let b_slot = self.get_or_alloc_slot(&variable.arguments[1]);
                if is_f32 {
                    if let Some(asm_op) = op.to_asm_op_f32() {
                        self.code_gen_f32_bin_op(asm_op, a_slot, b_slot, t_offset);
                    } else {
                        self.code_gen_f32_bin_op("addss", a_slot, b_slot, t_offset);
                    }
                } else if is_f64 {
                    if let Some(asm_op) = op.to_asm_op_f64() {
                        self.code_gen_f64_bin_op(asm_op, a_slot, b_slot, t_offset);
                    } else {
                        self.code_gen_f64_bin_op("addsd", a_slot, b_slot, t_offset);
                    }
                } else {
                    self.code_gen_bin_op(op.to_asm_op().unwrap_or("?"), a_slot, b_slot, t_offset);
                }
            }
        }
    }
}