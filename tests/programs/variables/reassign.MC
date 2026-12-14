include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int a = 1;
    printer::intiger(a);
    a = 99;
    printer::intiger(a);
    a = a + 1;
    printer::intiger(a);
}
# expect: 1
# expect: 99
# expect: 100
