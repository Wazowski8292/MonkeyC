include std/Output.MC;

fn fib(int n) -> int {
    if (n < 2) {
        return n;
    }
    int m1 = n - 1;
    int m2 = n - 2;
    int a = fib(m1);
    int b = fib(m2);
    return a + b;
}

fn main() {
    std/Output::Print printer;
    int r0 = fib(0);
    printer::intiger(r0);
    int r1 = fib(1);
    printer::intiger(r1);
    int r10 = fib(10);
    printer::intiger(r10);
}
# expect: 0
# expect: 1
# expect: 55
