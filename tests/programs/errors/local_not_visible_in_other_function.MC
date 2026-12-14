include std/Output.MC;

fn helper() -> int {
    return secret;
}

fn main() {
    std/Output::Print printer;
    int secret = 5;
    int r = helper();
    printer::intiger(r);
}
# expect-error: Undefined symbol: secret
