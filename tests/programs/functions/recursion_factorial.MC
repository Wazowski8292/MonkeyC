include std/Output.MC;

fn fact(int n) -> int {
    if (n < 2) {
        return 1;
    }
    int m = n - 1;
    int r = fact(m);
    return n * r;
}

fn main() {
    std/Output::Print printer;
    int a = fact(1);
    printer::intiger(a);
    int b = fact(5);
    printer::intiger(b);
    int c = fact(6);
    printer::intiger(c);
}
# expect: 1
# expect: 120
# expect: 720
