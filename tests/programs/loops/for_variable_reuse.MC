include std/Output.MC;

fn main() {
    std/Output::Print printer;
    for(int x = 0, x < 2, x += 1) {
        printer::intiger(x);
    }
    for(int x = 0, x < 2, x += 1) {
        printer::intiger(x);
    }
}
# expect: 0
# expect: 1
# expect: 0
# expect: 1
