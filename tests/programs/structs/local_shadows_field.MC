include std/Output.MC;

struct Test {
    int x = 5;
    int y = 6;

    fn add() -> int {
        int x = self::x;
        int y = self::y;
        return x + y;
    }
}

fn main() {
    std/Output::Print printer;
    Test a;
    int r = a::add();
    printer::intiger(r);
}
# expect: 11
