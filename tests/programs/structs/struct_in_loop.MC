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
    Counter c;
    for(int i = 0, i < 4, i += 1) {
        c::inc();
    }
    int r = c::get();
    printer::intiger(r);
}
# expect: 4
