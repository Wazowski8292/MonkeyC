include std/Output.MC;

struct Test {
    int x = 5;
    int y = 6;

    fn add() -> int {
        return self::x + self::y;
    }
}

fn compute() -> int {
    Test t;
    int r = t::add();
    return r;
}

fn main() {
    std/Output::Print printer;
    int r = compute();
    printer::intiger(r);
    int r2 = compute();
    printer::intiger(r2);
}
# expect: 11
# expect: 11
