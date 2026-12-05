//! Bindings to the statically linked engine (cxx bridge, C++ side in cxx/engine_bridge.cpp).
//!
//! The bridge and the engine libraries are built and linked by build.rs.

use std::sync::mpsc::Sender;

#[cxx::bridge(namespace = "nemesis::ffi")]
mod ffi {
    #[repr(u8)]
    #[derive(Debug)]
    enum RunResult {
        Success,
        Failed,
        Cancelled,
        Busy,
        InvalidArgs,
    }

    extern "Rust" {
        type EventSink;

        fn on_log(self: &EventSink, message: &[u8]);
        fn on_progress(self: &EventSink, step: u32, max: u32);
    }

    unsafe extern "C++" {
        include!("engine_bridge.h");

        fn run_engine(args: &[String], sink: &EventSink) -> RunResult;
        fn cancel_engine();
    }
}

pub use ffi::RunResult;

#[derive(Debug)]
pub enum EngineEvent {
    Log(String),
    Progress { step: u32, max: u32 },
    Finished(RunResult),
}

/// Receives the callbacks of one run, from any engine thread.
pub struct EventSink {
    sender: Sender<EngineEvent>,
    repaint: Box<dyn Fn() + Send + Sync>,
}

impl EventSink {
    fn send(&self, event: EngineEvent) {
        // The receiver is gone only when the window was closed: nothing to report to.
        let _ = self.sender.send(event);
        (self.repaint)();
    }

    fn on_log(&self, message: &[u8]) {
        self.send(EngineEvent::Log(String::from_utf8_lossy(message).into_owned()));
    }

    fn on_progress(&self, step: u32, max: u32) {
        self.send(EngineEvent::Progress { step, max });
    }
}

/// The engine. Holds no state: the engine itself is process global.
pub struct Engine;

impl Engine {
    /// Run the engine and block until it finishes. Events are sent to `sender`.
    ///
    /// `args` are command line style arguments; `args[0]` is the engine executable path.
    pub fn run(
        &self,
        args: &[String],
        sender: Sender<EngineEvent>,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> RunResult {
        let sink = EventSink { sender, repaint: Box::new(repaint) };
        ffi::run_engine(args, &sink)
    }

    /// Ask the running `run` to stop. Callable from any thread.
    pub fn cancel(&self) {
        ffi::cancel_engine();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_reports_failure_through_the_bridge() {
        let dir = std::env::temp_dir().join("nemesis_app_bridge_test");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Nemesis_Core_Engine").to_string_lossy().into_owned();
        let missing = dir.join("missing_data").to_string_lossy().into_owned();
        let args = [exe, "-p".into(), "win32".into(), "-d".into(), missing, "-m".into()];

        let (sender, receiver) = std::sync::mpsc::channel();
        let result = Engine.run(&args, sender, || {});
        let logs: Vec<_> = receiver.try_iter().filter(|event| matches!(event, EngineEvent::Log(_))).collect();

        assert_eq!(result, RunResult::Failed, "logs: {logs:?}");
        assert!(!logs.is_empty());
    }
}
