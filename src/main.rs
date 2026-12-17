use monkey_c::error_handler;
use monkey_c::head::Head;
use monkey_c::parse::flag_parser::parse_flags;
use monkey_c::parse::flags::Flags;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let flags = match parse_flags(args) {
        Ok(flags) => flags,
        Err(err) => {
            if error_handler::with_handler(|h| h.has_errors()) {
                error_handler::with_handler(|h| h.print_all_errors());
            }
            if !err.is_empty() {
                eprintln!("{err}");
            }
            return;
        }
    };

    let Some(file_name) = flags.iter().find_map(|f| match f {
        Flags::FileName(name) => Some(name.clone()),
        _ => None,
    }) else {
        return;
    };

    let mut head = Head::new(flags);
    head.compile(file_name);
}
