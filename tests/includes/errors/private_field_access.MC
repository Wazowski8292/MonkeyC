include Defs.MC import Box;

pub fn main() {
    Defs::Box b;
    print_int(b::secret);
}
# expect-error: 'secret' is neither a field nor a method of struct 'Box'

