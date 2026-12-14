include std/Output.MC;

struct Test {
    int x = 5;
    int y = 6;

    fn add() -> int {
        return self::x + self::y;
    }
}

fn main() {
    std/Output::Print printer;
    Test a;
    a::x = 20;
    int ax = a::x;
    printer::intiger(ax);
    int r = a::add();
    printer::intiger(r);
}
# expect: 20
# expect: 26
