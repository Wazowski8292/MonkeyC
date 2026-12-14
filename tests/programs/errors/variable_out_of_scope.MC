include std/Output.MC;

fn main() {
    std/Output::Print printer;
    for(int i = 0, i < 3, i += 1) {
        int inner = i;
    }
    printer::intiger(inner);
}
# expect-error: Undefined symbol: inner
