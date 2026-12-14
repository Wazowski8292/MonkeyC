include folder_a/Mod.MC;
include folder_b/Mod.MC;

pub fn main() {
    folder_a/Mod::First a;
    folder_b/Mod::Second b;
    print_int(a::val());
    print_int(b::val());
}
# expect: 11
# expect: 22

