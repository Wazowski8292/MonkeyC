mod array;
mod conditional;
mod function;
mod function_call;
mod helper;
mod inline_assembly;
mod loops;
mod r#return;
mod variable;

use crate::semantic_analyzer::TokenType;
use crate::three_address_code::{Tac, Type};
use std::collections::HashMap;
use std::vec::Vec;

const ARG_REGS: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];
const FP_ARG_REGS: [&str; 8] = ["xmm0", "xmm1", "xmm2", "xmm3", "xmm4", "xmm5", "xmm6", "xmm7"];

enum Slot {
    Mem(i32),
    Const(String),
    Data(String),
}

impl Slot {
    fn to_asm_op(&self) -> String {
        match self {
            Slot::Mem(off) => format!("[rbp - {}]", off),
            Slot::Const(val) => val.clone(),
            Slot::Data(label) => format!("[rel {}]", label),
        }
    }
}

struct CodeGen {
    file: Vec<String>,
    rodata: Vec<String>,
    slot_map: HashMap<String, (i32, TokenType, bool)>,
    offset: i32,
    current_fn: String,
    enbeded_funcs: Vec<String>,
    added_embedded_names: Vec<String>,
    fp_const_count: usize,
    param_int_idx: usize,
    param_fp_idx: usize,
}

impl CodeGen {
    pub fn new() -> Self {
        Self {
            file: vec![],
            rodata: vec![],
            slot_map: HashMap::new(),
            offset: 0,
            current_fn: String::new(),
            enbeded_funcs: vec![],
            added_embedded_names: vec![],
            fp_const_count: 0,
            param_int_idx: 0,
            param_fp_idx: 0,
        }
    }

    pub fn generate(&mut self, tac_table: Vec<Tac>) {
        for (_, tac) in tac_table.iter().enumerate() {
            match tac.tac_type {
                Type::Variable | Type::Reasingment => self.add_variable(tac),
                Type::ArrayDecl => self.add_array_decl(tac),
                Type::ArrayIndex => self.add_array_index(tac),
                Type::ArrayAssign => self.add_array_assign(tac),
                Type::AddressOf => self.add_address_of(tac),
                Type::Deref => self.add_deref(tac),
                Type::DerefAssign => self.add_deref_assign(tac),
                Type::Function => {
                    if !self.current_fn.is_empty() {
                        if self.current_fn == "main" {
                            self.add_exit_syscall();
                        } else {
                            self.add_epilogue();
                        }
                    }
                    self.slot_map.clear();
                    self.offset = 0;
                    self.param_int_idx = 0;
                    self.param_fp_idx = 0;
                    self.add_function(tac);
                }
                Type::Param => self.add_param(tac),
                Type::Call => self.add_function_call(tac),
                Type::Conditional => self.add_conditional(tac),
                Type::Loop => self.add_loop_start(tac),
                Type::ConditionalEnd => self.add_conditional_end(tac),
                Type::LoopEnd => self.add_loop_end(tac),
                Type::Label => self.emit_label(&tac.arguments[0]),
                Type::GetReturn => self.add_get_return(tac),
                Type::Return => self.add_return(tac),
                Type::InlineAssembly => self.add_inline_asm(tac),
                Type::Jump => {
                    let label = tac.arguments.get(0).map(String::as_str).unwrap_or("?");
                    self.emit(&format!("    jmp {}", label));
                    self.emit("");
                }
                Type::Import | Type::Export => {
                    todo!();
                }
                Type::Allias => {
                    if !self.current_fn.is_empty() {
                        if self.current_fn == "main" {
                            self.add_exit_syscall();
                        } else {
                            self.add_epilogue();
                        }
                    }
                    self.slot_map.clear();
                    self.offset = 0;
                    self.param_int_idx = 0;
                    self.param_fp_idx = 0;


                    let file_name = tac.arguments.get(0).map(String::as_str).unwrap_or("?");
                    let function_name = tac.arguments.get(1).map(String::as_str).unwrap_or("?");

                    self.emit(&format!("{}_{}:", file_name, function_name));
                    self.emit(&format!("    jmp {}", function_name));
                    self.emit("");
                }
            }
        }
        if !self.current_fn.is_empty() {
            if self.current_fn == "main" {
                self.add_exit_syscall();
            } else {
                self.add_epilogue();
            }
        }
    }
}

pub fn generate_assembly(tac_table: Vec<Tac>, exports: Vec<String>, imports: Vec<String>, is_entry: bool) -> Vec<String> {
    let mut code_gen = CodeGen::new();
    code_gen.generate(tac_table);

    let mut out = vec![
        "bits 64".to_string(),
        "".to_string(),
        "section .data".to_string(),
        "    fmt_int    db \"%d\", 10, 0".to_string(),
        "    fmt_float    db \"%f\", 10, 0".to_string(),
        "    fmt_bool   db \"%s\", 10, 0".to_string(),
        "    fmt_char   db \"%c\", 10, 0".to_string(),
        "    fmt_string db \"%s\", 10, 0".to_string(),
        "    str_true   db \"true\", 0".to_string(),
        "    str_false  db \"false\", 0".to_string(),
        "".to_string(),
    ];

    if !code_gen.rodata.is_empty() {
        out.push("section .rodata".to_string());
        out.extend(code_gen.rodata);
        out.push("".to_string());
    }

    out.push("section .text".to_string());
    out.push("    extern printf".to_string());
    for import in imports {
        out.push(format!("    extern {}", import));
    }
    if is_entry {
        out.push("    global main".to_string());
    }
    for export in exports {
        out.push(format!("    global {}", export));
    }
    out.push(String::new());
    out.extend(code_gen.enbeded_funcs);
    out.extend(code_gen.file);
    out
}
