include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int a = 7;
    int b = 3;
    int sum = a + b;
    int diff = a - b;
    int prod = a * b;
    # int quot = a / b;
    printer::intiger(sum);
    printer::intiger(diff);
    printer::intiger(prod);
    # printer::intiger(quot);
}
# expect: 10
# expect: 4
# expect: 21
