include std/Output.MC;

fn main() {
    std/Output::Print printer;
    char text[3] = {'a' , 'b' , 'c'};
    printer::character(text[0]);
    printer::character(text[2]);
    printer::character(text[1]);
}
# expect: acb
