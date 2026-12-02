include Defs.MC import PrivateStruct;

pub fn main() {
    Defs::PrivateStruct p;
}
# expect-error: PrivateStruct is not defined, or it is not public

