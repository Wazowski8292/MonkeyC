include std/Output.MC;

fn twice() -> int {
    return 1;
}

fn twice() -> int {
    return 2;
}

fn main() {
    std/Output::Print printer;
    int r = twice();
    printer::intiger(r);
}
# expect-error: already
