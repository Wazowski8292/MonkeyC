include std/Output.MC;

fn seven() -> int {
    return 7;
}

fn main() {
    std/Output::Print printer;
    int r = seven();
    printer::intiger(r);
}
# expect: 7
