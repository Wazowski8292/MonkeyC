use super::{CodeGen, Slot};
use crate::semantic_analyzer::TokenType;
use crate::three_address_code::Tac;

impl CodeGen {
    pub(super) fn add_address_of(&mut self, tac: &Tac) {
        let dst_name = tac.result.as_deref().unwrap_or("");
        let src_name = tac.arguments.get(0).map(String::as_str).unwrap_or("");

        let dst_offset = match self.get_or_alloc_slot(dst_name) {
            Slot::Mem(off) => off,
            _ => panic!("address-of destination must be a memory slot"),
        };

        let src_offset = match self.get_or_alloc_slot(src_name) {
            Slot::Mem(off) => off,
            _ => panic!("address-of source must be a memory slot"),
        };

        self.emit(&format!("    lea rax, [rbp - {}]", src_offset));
        self.emit(&format!("    mov [rbp - {}], rax", dst_offset));
        self.emit("");
    }

    pub(super) fn add_deref(&mut self, tac: &Tac) {
        let dst_name = tac.result.as_deref().unwrap_or("");
        let ptr_name = tac.arguments.get(0).map(String::as_str).unwrap_or("");

        let dst_offset = match self.get_or_alloc_slot(dst_name) {
            Slot::Mem(off) => off,
            _ => panic!("dereference destination must be a memory slot"),
        };

        let is_literal = {
            let tok = TokenType::from_str(ptr_name);
            TokenType::is_value(tok.clone()) && tok.clone() != TokenType::Unknow
        };

        if is_literal || !self.slot_map.contains_key(ptr_name) {
            let val_slot = self.get_or_alloc_slot(ptr_name);
            self.code_gen_bin_copy(val_slot, dst_offset);
        } else {
            let ptr_offset = match self.get_or_alloc_slot(ptr_name) {
                Slot::Mem(off) => off,
                _ => panic!("dereference source must be a memory slot"),
            };
            self.emit(&format!("    mov rax, [rbp - {}]", ptr_offset));
            self.emit("    mov rax, [rax]");
            self.emit(&format!("    mov [rbp - {}], rax", dst_offset));
            self.emit("");
        }
    }

    pub(super) fn add_deref_assign(&mut self, tac: &Tac) {
        let ptr_name = tac.arguments.get(0).map(String::as_str).unwrap_or("");
        let val_name = tac.arguments.get(1).map(String::as_str).unwrap_or("");

        let ptr_offset = match self.get_or_alloc_slot(ptr_name) {
            Slot::Mem(off) => off,
            _ => panic!("deref-assign pointer must be a memory slot"),
        };
        let val_slot = self.get_or_alloc_slot(val_name);

        let is_f32 = self.is_float_operand(val_name, Some(tac));
        let is_f64 = self.is_double_operand(val_name, Some(tac));

        if is_f32 {
            self.emit(&format!("    movss xmm0, dword {}", val_slot.to_asm_op()));
            self.emit(&format!("    mov rax, [rbp - {}]", ptr_offset));
            self.emit("    movss dword [rax], xmm0");
            self.emit("");
        } else if is_f64 {
            self.emit(&format!("    movsd xmm0, qword {}", val_slot.to_asm_op()));
            self.emit(&format!("    mov rax, [rbp - {}]", ptr_offset));
            self.emit("    movsd qword [rax], xmm0");
            self.emit("");
        } else {
            self.emit(&format!("    mov rax, [rbp - {}]", ptr_offset));
            self.emit(&format!("    mov rbx, {}", val_slot.to_asm_op()));
            self.emit("    mov [rax], rbx");
            self.emit("");
        }
    }

    pub(super) fn add_array_decl(&mut self, tac: &Tac) {
        let name = tac.result.as_deref().unwrap_or("");
        let size = tac.arguments.get(0).and_then(|s| s.parse::<i32>().ok()).unwrap_or(1);
        self.offset -= size * 8;
        self.slot_map.insert(name.to_string(), (self.offset, tac.value_type.clone().unwrap_or(TokenType::Int), false));
    }

    pub(super) fn add_array_index(&mut self, tac: &Tac) {
        let dst_name = tac.result.as_deref().unwrap_or("");
        let array_name = tac.arguments.get(0).map(String::as_str).unwrap_or("");
        let index_arg = tac.arguments.get(1).map(String::as_str).unwrap_or("0");

        let base_offset = match self.get_or_alloc_slot(array_name) {
            Slot::Mem(off) => off,
            _ => panic!("array base must be a memory slot"),
        };
        let dst_offset = match self.get_or_alloc_slot(dst_name) {
            Slot::Mem(off) => off,
            _ => panic!("array index destination must be a memory slot"),
        };

        self.emit_array_base(array_name, base_offset);
        if index_arg.parse::<i64>().is_ok() {
            self.emit(&format!("    mov rbx, {}", index_arg));
        } else {
            let idx_slot = self.get_or_alloc_slot(index_arg);
            self.emit(&format!("    mov rbx, {}", idx_slot.to_asm_op()));
        }
        self.emit("    imul rbx, 8");
        self.emit("    add rax, rbx");
        self.emit("    mov rcx, [rax]");
        self.emit(&format!("    mov [rbp - {}], rcx", dst_offset));
        self.emit("");
    }

    pub(super) fn add_array_assign(&mut self, tac: &Tac) {
        let array_name = tac.result.as_deref().unwrap_or("");
        let index_arg = tac.arguments.get(0).map(String::as_str).unwrap_or("0");
        let val_arg = tac.arguments.get(1).map(String::as_str).unwrap_or("0");

        let base_offset = match self.get_or_alloc_slot(array_name) {
            Slot::Mem(off) => off,
            _ => panic!("array base must be a memory slot"),
        };
        let val_slot = self.get_or_alloc_slot(val_arg);

        self.emit_array_base(array_name, base_offset);
        if index_arg.parse::<i64>().is_ok() {
            self.emit(&format!("    mov rbx, {}", index_arg));
        } else {
            let idx_slot = self.get_or_alloc_slot(index_arg);
            self.emit(&format!("    mov rbx, {}", idx_slot.to_asm_op()));
        }
        self.emit("    imul rbx, 8");
        self.emit("    add rax, rbx");
        self.emit(&format!("    mov rcx, {}", val_slot.to_asm_op()));
        self.emit("    mov [rax], rcx");
        self.emit("");
    }

    fn emit_array_base(&mut self, array_name: &str, base_offset: i32) {
        let op = if self.get_slot_info(array_name).1 { "mov" } else { "lea" };
        self.emit(&format!("    {} rax, [rbp - {}]", op, base_offset));
    }
}
