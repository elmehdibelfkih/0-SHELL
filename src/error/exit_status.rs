#![allow(dead_code)]

/// Success
pub const SUCCESS: i32 = 0;
/// General errors
pub const GENERAL_ERROR: i32 = 1;
/// Misuse of shell builtins
pub const MISUSE_OF_SHELL_BUILTINS: i32 = 2;
/// Command invoked cannot execute
pub const COMMAND_NOT_EXECUTABLE: i32 = 126;
/// Command not found
pub const COMMAND_NOT_FOUND: i32 = 127;
/// Invalid argument to exit
pub const INVALID_ARGUMENT_TO_EXIT: i32 = 128;
/// Fatal error signal "n"
pub const FATAL_ERROR_SIGNAL: i32 = 128;
/// Script terminated by Ctrl-C
pub const TERMINATED_BY_CTRL_C: i32 = 130;

/// Returns the description of an exit status.
pub fn description(status: i32) -> Option<&'static str> {
    match status {
        SUCCESS => Some("Success"),
        GENERAL_ERROR => Some("General error"),
        MISUSE_OF_SHELL_BUILTINS => Some("Misuse of shell builtins"),
        COMMAND_NOT_EXECUTABLE => Some("Command invoked cannot execute"),
        COMMAND_NOT_FOUND => Some("Command not found"),
        INVALID_ARGUMENT_TO_EXIT => Some("Invalid argument to exit"),
        TERMINATED_BY_CTRL_C => Some("Script terminated by Ctrl-C"),
        129..=255 => Some("Fatal error signal"),
        _ => None,
    }
}
