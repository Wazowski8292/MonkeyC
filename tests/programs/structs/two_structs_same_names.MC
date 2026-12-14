include std/Output.MC;

struct Test {
    int x = 5;
    int y = 6;

    fn add() -> int {
        return self::x + self::y;
    }
}

struct SecondTest {
    int x = 7;
    int y = 8;

    fn add() -> int {
        return self::x + self::y;
    }
}

fn main() {
    std/Output::Print printer;
    Test a;
    SecondTest b;

    int ra = a::add();
    printer::intiger(ra);
    int rb = b::add();
    printer::intiger(rb);
}
# expect: 11
# expect: 15
