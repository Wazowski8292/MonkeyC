include std/Output.MC;

struct Counter {
    int n = 0;

    fn inc() {
        self::n = self::n + 1;
    }

    fn get() -> int {
        return self::n;
    }
}

fn main() {
    std/Output::Print printer;
    Counter a;
    Counter b;
    a::inc();
    a::inc();
    b::inc();
    int ra = a::get();
    printer::intiger(ra);
    int rb = b::get();
    printer::intiger(rb);
}
# expect: 2
# expect: 1
