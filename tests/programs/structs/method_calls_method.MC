include std/Output.MC;

struct Calc {
    int a = 3;
    int b = 4;

    fn sum() -> int {
        return self::a + self::b;
    }

    fn sum_again() -> int {
        int s = self::sum();
        return s;
    }
}

fn main() {
    std/Output::Print printer;
    Calc c;
    int r = c::sum_again();
    printer::intiger(r);
}
# expect: 7
