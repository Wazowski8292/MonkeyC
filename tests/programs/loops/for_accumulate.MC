include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int total = 0;
    for(int i = 1, i < 6, i += 1) {
        total += i;
    }
    printer::intiger(total);
}
# expect: 15
