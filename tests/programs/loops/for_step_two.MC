include std/Output.MC;

fn main() {
    std/Output::Print printer;
    for(int x = 0, x < 10, x += 2) {
        printer::intiger(x);
    }
}
# expect: 0
# expect: 2
# expect: 4
# expect: 6
# expect: 8
