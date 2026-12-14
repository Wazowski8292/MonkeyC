include std/Output.MC;

fn inner() -> int {
    return 7;
}

fn outer() -> int {
    int v = inner();
    return v + 1;
}

fn main() {
    std/Output::Print printer;
    int r = outer();
    printer::intiger(r);
}
# expect: 8
