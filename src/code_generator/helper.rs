use super::{CodeGen, Slot};
use crate::semantic_analyzer::TokenType;
use crate::three_address_code::Tac;

impl CodeGen {
    pub fn emit(&mut self, instr: &str) {
        self.file.push(instr.to_string());
    }

    pub fn emit_label(&mut self, label: &str) {
        self.file.push(format!("    {}:", label));
    }

    pub fn tac_is_float(tac: &Tac) -> bool {
        matches!(tac.value_type, Some(TokenType::Float) | Some(TokenType::FloatLiteral))
    }

    pub fn tac_is_double(tac: &Tac) -> bool {
        matches!(tac.value_type, Some(TokenType::Double) | Some(TokenType::DoubleLiteral))
    }

    pub fn get_slot_info(&self, name: &str) -> (TokenType, bool) {
        self.slot_map.get(name).map(|(_, tok, is_ptr)| (tok.clone(), *is_ptr)).unwrap_or_else(|| (TokenType::from_str(name), false))
    }

    pub fn is_float_operand(&self, name: &str, tac: Option<&Tac>) -> bool {
        let (tok, is_ptr) = self.get_slot_info(name);
        let from_tac = tac.map(Self::tac_is_float).unwrap_or(false);
        (from_tac || matches!(tok, TokenType::Float | TokenType::FloatLiteral)) && !is_ptr
    }

    pub fn is_double_operand(&self, name: &str, tac: Option<&Tac>) -> bool {
        let (tok, is_ptr) = self.get_slot_info(name);
        let from_tac = tac.map(Self::tac_is_double).unwrap_or(false);
        (from_tac || matches!(tok, TokenType::Double | TokenType::DoubleLiteral)) && !is_ptr
    }

    pub fn code_gen_bin_copy(&mut self, a: Slot, t_offset: i32) {
        self.emit(&format!("    mov rax, {}", a.to_asm_op()));
        self.emit(&format!("    mov [rbp - {}], rax", t_offset));
        self.emit("");
    }
    pub fn get_or_alloc_slot(&mut self, name: &str) -> Slot {
        let token = TokenType::from_str(name);

        if token == TokenType::FloatLiteral {
            let label = format!("__flt_{}", self.fp_const_count);
            self.fp_const_count += 1;
            let val = if name.ends_with('f') || name.ends_with('F') { &name[..name.len() - 1] } else { name };
            self.rodata.push(format!("    {} dd {}", label, val));
            return Slot::Data(label);
        }

        if token == TokenType::DoubleLiteral {
            let label = format!("__dbl_{}", self.fp_const_count);
            self.fp_const_count += 1;
            self.rodata.push(format!("    {} dq {}", label, name));
            return Slot::Data(label);
        }

        if TokenType::is_value(token.clone()) && token.clone() != TokenType::Unknow {
            if token == TokenType::BoolLiteral {
                if name == "true" {
                    return Slot::Const(1.to_string());
                } else {
                    return Slot::Const(0.to_string());
                }
            }

            return Slot::Const(name.to_string());
        }

        if let Some(&(existing, _, _ptr)) = self.slot_map.get(name) {
            return Slot::Mem(-existing);
        }
        self.offset -= 8;
        self.slot_map.insert(name.to_string(), (self.offset, token, false));
        Slot::Mem(-self.offset)
    }
}
