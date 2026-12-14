include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int i = 10;
    while (i < 5) {
        printer::intiger(i);
        i++;
    }
    printer::intiger(0);
}
# expect: 0
