include Defs.MC import Pair;

pub fn main() {
    Defs::Pair p;
    print_int(p::x);
    print_int(p::y);
    p::x = 42;
    print_int(p::x);
}
# expect: 5
# expect: 12
# expect: 42

