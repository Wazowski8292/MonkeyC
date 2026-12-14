include std/Output.MC;

fn add(int a; int b) -> int {
    return a + b;
}

fn main() {
    std/Output::Print printer;
    int a = add(1; 1.5f);
    printer::intiger(a);
}
# expect-error: Type mismatch for argument 2 of function call
