include std/Output.MC;

struct Pair {
    int x = 5;
    int y = 6;
}

fn main() {
    std/Output::Print printer;
    Pair p;
    int px = p::x;
    int py = p::y;
    printer::intiger(px);
    printer::intiger(py);
}
# expect: 5
# expect: 6
