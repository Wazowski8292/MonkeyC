include folder_a/Mod.MC;
include folder_b/Mod.MC;
include std/Output.MC;

pub fn main() {
    std/Output::Print printer;
    folder_a/Mod::First a;
    folder_b/Mod::Second b;
    int va = a::val();
    int vb = b::val();
    printer::intiger(va);
    printer::intiger(vb);
}
# expect: 11
# expect: 22

