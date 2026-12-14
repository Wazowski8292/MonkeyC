include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int a = 1;
    int b = 2;
    int c = 3;
    int d = 4;
    int e = 5;
    int total = a + b + c + d + e;
    printer::intiger(total);
    printer::intiger(a);
    printer::intiger(e);
}
# expect: 15
# expect: 1
# expect: 5
