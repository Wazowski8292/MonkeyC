include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int a = 5;
    int r = a::add();
    printer::intiger(r);
}
# expect-error: add
