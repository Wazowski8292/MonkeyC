use super::CodeGen;
use crate::three_address_code::{Operator, Tac};

impl CodeGen {
    pub(super) fn emit_condition_jump(&mut self, label: &str, tac: &Tac) {
        match (&tac.operator, tac.arguments.get(1..).unwrap_or(&[])) {
            (Some(op), [left, right]) => {
                let a_slot = self.get_or_alloc_slot(left);
                let b_slot = self.get_or_alloc_slot(right);

                let is_f32 = self.is_float_operand(left, Some(tac)) || self.is_float_operand(right, Some(tac));
                let is_f64 = self.is_double_operand(left, Some(tac)) || self.is_double_operand(right, Some(tac));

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

                let is_fp = is_f32 || is_f64;
                let jump_mnemonic = match (op, is_fp) {
                    (Operator::LogicalEquals, _) => "jne",
                    (Operator::NotEquals, _) => "je",
                    (Operator::GreaterThan, false) => "jle",
                    (Operator::GreaterThan, true) => "jbe",
                    (Operator::LessThan, false) => "jge",
                    (Operator::LessThan, true) => "jae",
                    _ => panic!("unsupported conditional operator: {:?}", op),
                };
                self.emit(&format!("    {} {}", jump_mnemonic, label));
            }
            (_, [value]) => {
                let slot = self.get_or_alloc_slot(value);
                let is_f32 = self.is_float_operand(value, Some(tac));
                let is_f64 = self.is_double_operand(value, Some(tac));

                if is_f32 {
                    self.emit(&format!("    movss xmm0, dword {}", slot.to_asm_op()));
                    self.emit("    xorps xmm1, xmm1");
                    self.emit("    ucomiss xmm0, xmm1");
                    self.emit(&format!("    je {}", label));
                } else if is_f64 {
                    self.emit(&format!("    movsd xmm0, qword {}", slot.to_asm_op()));
                    self.emit("    xorpd xmm1, xmm1");
                    self.emit("    ucomisd xmm0, xmm1");
                    self.emit(&format!("    je {}", label));
                } else {
                    self.emit(&format!("    mov rax, {}", slot.to_asm_op()));
                    self.emit("    test rax, rax");
                    self.emit(&format!("    je {}", label));
                }
            }
            _ => panic!("TAC has no usable condition"),
        }
        self.emit("");
    }

    pub(super) fn add_conditional(&mut self, conditional: &Tac) {
        let label = conditional.arguments.get(0).expect("conditional TAC needs a label").clone();
        self.emit_condition_jump(&label, conditional);
    }

    pub(super) fn add_conditional_end(&mut self, conditional: &Tac) {
        let label = conditional.arguments.get(0).map(String::as_str).unwrap_or("?");
        self.emit_label(label);
        self.emit("");
    }
}
