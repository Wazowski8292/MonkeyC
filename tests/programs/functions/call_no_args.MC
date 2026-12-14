include std/Output.MC;

fn hello() {
    std/Output::Print printer;
    printer::intiger(1);
}

fn main() {
    hello();
    hello();
}
# expect: 1
# expect: 1
