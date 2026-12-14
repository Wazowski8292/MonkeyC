include std/Output.MC;

fn main() {
    std/Output::Print printer;
    for(int x = 5, x < 5, x += 1) {
        printer::intiger(x);
    }
    printer::intiger(7);
}
# expect: 7
