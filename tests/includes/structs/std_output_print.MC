include std/Output.MC;

pub fn main() {
    std/Output::Print b;
    b::intiger(4);
    b::floating(3.5f);
    b::boolean(true);
    b::boolean(false);
    b::character('Z');
}
# expect: 4
# expect: 3.500000
# expect: true
# expect: false
# expect: Z

