include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int r = later();
    printer::intiger(r);
}

fn later() -> int {
    return 9;
}
# ignore: functions must currently be defined before they are called (analyzer reports "Undefined symbol: later")
# expect: 9
