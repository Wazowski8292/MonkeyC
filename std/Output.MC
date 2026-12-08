pub struct Print {
    pub fn intiger(int a) {
        asm {
            lea rdi, [rel fmt_int]
            xor eax, eax
            call printf
        }
    }

    pub fn floating(float a) {
        asm {
            cvtss2sd xmm0, xmm0
            lea rdi, [rel fmt_float]
            mov eax, 1
            call printf
        }
    }

    pub fn boolean(bool a) {
        asm {
            lea rsi, [rel str_true]
            lea rax, [rel str_false]
            test dil, dil
            cmovz rsi, rax
            lea rdi, [rel fmt_bool]
            xor eax, eax
            call printf
        }
    }

    pub fn string(str a) {
        asm {
            mov rsi, rdi
            lea rdi, [rel fmt_string]
            xor eax, eax
            call printf
        }
    }

    pub fn character(char a) {
        asm {
            mov esi, edi
            lea rdi, [rel fmt_char]
            xor eax, eax
            call printf
        }
    }
}

fn main() {

    }
