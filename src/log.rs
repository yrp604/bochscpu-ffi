use std::sync::Once;

use log::LevelFilter;

/// Set the log level: 0 error, 1 warn, 2 info, 3 debug, 4 and up trace.
///
/// Can be called again to change the level. In release builds bochscpu
/// doesn't pass bochs' own messages on (formatting them is too slow), except
/// fatal ones, which are always printed.
#[unsafe(no_mangle)]
pub extern "C" fn bochscpu_log_set_level(level: usize) {
    static INIT: Once = Once::new();

    // a logger can only be installed once, so install one that passes
    // everything and filter with the max level instead. If the process
    // already installed its own logger this just sets the level
    INIT.call_once(|| {
        let _ = stderrlog::new().verbosity(4).init();
    });

    log::set_max_level(match level {
        0 => LevelFilter::Error,
        1 => LevelFilter::Warn,
        2 => LevelFilter::Info,
        3 => LevelFilter::Debug,
        _ => LevelFilter::Trace,
    });
}
