pub struct Print {
    pub fn intiger(int a) {
        asm {
            mov esi, esi
            lea rdi, [rel fmt_int]
            xor eax, eax
            call printf wrt ..plt
        }
    }

    pub fn floating(float a) {
        asm {
            cvtss2sd xmm0, xmm0
            lea rdi, [rel fmt_float]
            mov eax, 1
            call printf wrt ..plt
        }
    }

    pub fn boolean(bool a) {
        asm {
            test esi, esi
            lea rsi, [rel str_true]
            lea rax, [rel str_false]
            cmovz rsi, rax
            lea rdi, [rel fmt_bool]
            xor eax, eax
            call printf wrt ..plt
        }
    }

    pub fn string(str a) {
        asm {
            mov rsi, rsi
            lea rdi, [rel fmt_string]
            xor eax, eax
            call printf wrt ..plt
        }
    }

    pub fn character(char a) {
        asm {
            mov esi, esi
            lea rdi, [rel fmt_char]
            xor eax, eax
            call printf wrt ..plt
        }
    }
}

fn main() {

}
