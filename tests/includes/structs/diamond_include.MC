include Shared.MC import Vec2;
include ModA.MC import main;

pub fn main() {
    Shared::Vec2 v;
    print_int(v::y);
}
# expect: 4

