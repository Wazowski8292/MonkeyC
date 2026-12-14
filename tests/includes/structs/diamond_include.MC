include Shared.MC import Vec2;
include ModA.MC import main;
include std/Output.MC;

pub fn main() {
    std/Output::Print printer;
    Shared::Vec2 v;
    int vy = v::y;
    printer::intiger(vy);
}
# expect: 4

