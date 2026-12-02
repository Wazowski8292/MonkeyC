include Lib.MC import add_one;

pub fn main() {
    int x = Lib::add_one(1, 2);
}
# expect-error: Too many arguments

