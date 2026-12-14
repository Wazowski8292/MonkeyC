include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int i = 0;
    int sum = 0;
    while (i < 5) {
        sum = sum + i;
        i++;
    }
    printer::intiger(sum);
}
# expect: 10
