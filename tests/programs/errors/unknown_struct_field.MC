include std/Output.MC;

struct Pair {
    int x = 1;
}

fn main() {
    std/Output::Print printer;
    Pair p;
    int v = p::nope;
    printer::intiger(v);
}
# expect-error: 'nope' is neither a field nor a method of struct 'Pair'
