use std::sync::atomic::{AtomicU8, Ordering};
use crate::ordered_string_enum;
use chrono::prelude::Utc;
use godot::global::godot_print;
use godot::prelude::{godot_api, GString, Gd, GodotClass, GodotConvert, IRefCounted, NodePath};

ordered_string_enum! {
    enum Level default Trace {
        Error = "ERROR",
        Warn = "WARN",
        Info = "INFO",
        Debug = "DEBUG",
        Trace = "TRACE"
    }
}

// Rank of the most verbose level that is printed anywhere; set from GDScript at startup.
static GLOBAL_LEVEL: AtomicU8 = AtomicU8::new(Level::Trace as u8);

/// True when a message of `level` passes both the logger's own limit and the global one.
/// Levels are ordered from least verbose (`Error`) to most verbose (`Trace`).
fn passes(max_level: Level, global_rank: u8, level: Level) -> bool {
    level <= max_level && (level as u8) <= global_rank
}

#[derive(GodotClass)]
#[class(init)]
pub struct Log {
    max_level: Level,
    path: NodePath
}

#[godot_api]
impl IRefCounted for Log {
    
}

#[godot_api]
impl Log {

    #[func]
    pub fn create(level: Level, path: NodePath) -> Gd<Self> {
        Gd::from_object(Log {
            max_level: level,
            path,
        })
    }

    #[func]
    pub fn global_info(level: Level, message: String) {
        Log::write(Level::Trace, level, message, "global".to_string())
    }
    
    #[func]
    pub fn global_level_update(new_level: Level) {
        GLOBAL_LEVEL.store(new_level as u8, Ordering::Relaxed);
    }
    
    #[func]
    pub fn info(&self, message: String) {
        Log::write(self.max_level, Level::Info, message, self.path.to_string());
    }

    #[func]
    pub fn warn(&self, message: String) {
        Log::write(self.max_level, Level::Warn, message, self.path.to_string());
    }

    #[func]
    pub fn error(&self, message: String) {
        Log::write(self.max_level, Level::Error, message, self.path.to_string());
    }

    #[func]
    pub fn trace(&self, message: String) {
        Log::write(self.max_level, Level::Trace, message, self.path.to_string());
    }

    #[func]
    pub fn debug(&self, message: String) {
        Log::write(self.max_level, Level::Debug, message, self.path.to_string());
    }

    fn write(max_level: Level, level: Level, message: String, path: String) {
        if passes(max_level, GLOBAL_LEVEL.load(Ordering::Relaxed), level) {
            godot_print!(
                "{} {:<5} [{}] {}",
                Utc::now().format("%Y-%m-%d %H:%M:%S,%3f"),
                level,
                path,
                message
            );
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_ordered_from_error_to_trace() {
        assert!(Level::Error < Level::Warn);
        assert!(Level::Warn < Level::Info);
        assert!(Level::Info < Level::Debug);
        assert!(Level::Debug < Level::Trace);
    }

    #[test]
    fn filter_uses_levels_not_addresses() {
        let all = Level::Trace as u8;
        assert!(passes(Level::Trace, all, Level::Error));
        assert!(passes(Level::Trace, all, Level::Trace));
        assert!(passes(Level::Info, all, Level::Warn));
        assert!(!passes(Level::Info, all, Level::Debug));
        // The global limit caps every logger.
        assert!(!passes(Level::Trace, Level::Warn as u8, Level::Info));
        assert!(passes(Level::Trace, Level::Warn as u8, Level::Error));
    }
}
