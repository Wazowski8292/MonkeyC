include std/Output.MC;

fn change(int n) -> int {
    n = n + 100;
    return n;
}

fn main() {
    std/Output::Print printer;
    int a = 1;
    int r = change(a);
    printer::intiger(r);
    printer::intiger(a);
}
# expect: 101
# expect: 1
