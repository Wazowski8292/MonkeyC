include Lib.MC import add_one;

pub fn main() {
    str s = Lib::add_one(5);
}
# expect-error: Type mismatch

