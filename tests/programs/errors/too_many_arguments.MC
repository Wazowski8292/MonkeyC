include std/Output.MC;

fn one(int a) -> int {
    return a;
}

fn main() {
    std/Output::Print printer;
    int r = one(1 , 2 , 3);
    printer::intiger(r);
}
# expect-error: Too many arguments for function call
