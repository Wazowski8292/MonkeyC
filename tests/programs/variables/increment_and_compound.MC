include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int i = 5;
    i++;
    printer::intiger(i);

    int x = 5;
    x += 3;
    printer::intiger(x);
    x -= 2;
    printer::intiger(x);
}
# expect: 6
# expect: 8
# expect: 6
