include std/Output.MC;

fn add(int a ; int b) -> int {
    return a + b;
}

fn main() {
    std/Output::Print printer;
    int r1 = add(2 ; 3);
    printer::intiger(r1);
    int r2 = add(10 ; 20);
    printer::intiger(r2);
}
# expect: 5
# expect: 30
