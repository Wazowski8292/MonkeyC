#[derive(Clone, PartialEq, Debug)]
pub enum Flags {
    DebugParser,
    DebugSemanticAnalyzer,
    DebugTac,
    VerboseDebug,
    KeepAsm,
    NoWarnings,
    StrictWarnings,
    Help,
    IncludeObj(Vec<String>),
    FileName(String),
}

impl Flags {
    pub const DEBUG: [Flags; 7] = [
        Flags::DebugParser,
        Flags::DebugSemanticAnalyzer,
        Flags::DebugTac,
        Flags::KeepAsm,
        Flags::NoWarnings,
        Flags::StrictWarnings,
        Flags::FileName(String::new()),
    ];

    pub fn from_string(name: &str) -> Option<Flags> {
        match name {
            "-pd" => Some(Flags::DebugParser),
            "-sd" => Some(Flags::DebugSemanticAnalyzer),
            "-td" => Some(Flags::DebugTac),
            "-dd" | "-v" => Some(Flags::VerboseDebug),
            "-asm" | "--keep-asm" => Some(Flags::KeepAsm),
            "-nwar" | "--no-warnings" => Some(Flags::NoWarnings),
            "-swar" | "--strict-warnings" => Some(Flags::StrictWarnings),
            "-h" | "--help" => Some(Flags::Help),

            _ if name.trim_matches('"').ends_with(".o") => {
                Some(Flags::IncludeObj(name.trim_matches('"').split_whitespace().map(String::from).collect()))
            }
            _ if name.trim_matches('"').ends_with(".MC") => Some(Flags::FileName(name.trim_matches('"').to_string())),
            _ => None,
        }
    }
}
