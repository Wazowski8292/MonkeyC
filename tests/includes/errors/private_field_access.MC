include Defs.MC import Box;
include std/Output.MC;

pub fn main() {
    std/Output::Print printer;
    Defs::Box b;
    int v = b::secret;
    printer::intiger(v);
}
# expect-error: 'secret' is neither a field nor a method of struct 'Box'

