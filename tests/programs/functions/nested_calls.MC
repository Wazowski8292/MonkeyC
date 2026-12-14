include std/Output.MC;

fn twice(int n) -> int {
    return n * 2;
}

fn add(int a ; int b) -> int {
    return a + b;
}

fn main() {
    std/Output::Print printer;
    int s = add(3 ; 4);
    int t = twice(s);
    printer::intiger(t);

    int one = 1;
    int two = 2;
    int x = twice(one);
    int y = twice(two);
    int z = add(x ; y);
    printer::intiger(z);
}
# expect: 14
# expect: 6
