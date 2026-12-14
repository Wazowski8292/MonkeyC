include std/Output.MC;

fn main() {
    std/Output::Print printer;
    char text[5] = {'h' , 'e' , 'l' , 'l' , 'o'};

    int count = 0;
    while (count < 5) {
        printer::character(text[count]);
        count++;
    }
}
# expect: hello
