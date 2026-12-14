include Defs.MC import Pair;
include std/Output.MC;

pub fn main() {
    std/Output::Print printer;
    Defs::Pair p;
    int px = p::x;
    int py = p::y;
    printer::intiger(px);
    printer::intiger(py);
    p::x = 42;
    int px2 = p::x;
    printer::intiger(px2);
}
# expect: 5
# expect: 12
# expect: 42

