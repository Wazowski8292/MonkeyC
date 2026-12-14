include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int a = 2 + 3 * 4;
    int b = 20 - 6 - 4;
    printer::intiger(a);
    printer::intiger(b);
}
# expect: 14
# expect: 10
