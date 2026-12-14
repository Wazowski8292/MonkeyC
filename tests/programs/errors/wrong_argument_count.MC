include std/Output.MC;

fn add(int a , int b) -> int {
    return a + b;
}

fn main() {
    std/Output::Print printer;
    int r = add(1);
    printer::intiger(r);
}
# expect-error: Expected: 2
