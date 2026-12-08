use super::CodeGen;
use crate::three_address_code::Tac;

impl CodeGen {
    pub(super) fn add_loop_start(&mut self, loop_tac: &Tac) {
        let label = loop_tac.arguments.get(0).expect("loop TAC needs a label").clone();
        self.emit_condition_jump(&label, loop_tac);
    }

    pub(super) fn add_loop_end(&mut self, loop_tac: &Tac) {
        let label = loop_tac.arguments.get(0).map(String::as_str).unwrap_or("?");

        self.emit(&format!("    jmp {}_loop", label));
        self.emit("");
        self.emit_label(label);
        self.emit("");
    }
}
