include std/Output.MC;

struct SecondTest {
    int x = 7;
    int y = 8;
}

fn main() {
    std/Output::Print printer;
    SecondTest b;
    int r = b::add();
    printer::intiger(r);
}
# expect-error: 'add' is neither a field nor a method of struct 'SecondTest'
