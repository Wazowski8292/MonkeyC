include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int i = 4;
    while (i < 5) {
        printer::intiger(i);
        i++;
    }
}
# expect: 4
