// C++ side of the cxx bridge declared in src/engine.rs.
#pragma once

#include <cstdint>

#include "rust/cxx.h"

namespace nemesis::ffi
{
    // Defined by the bridge (src/engine.rs).
    struct EventSink;
    enum class RunResult : std::uint8_t;

    /// Run the engine with command line style arguments (UTF-8; `args[0]` is the engine executable path)
    /// and block until it finishes. Log lines and progress are reported to `sink`, from any thread.
    ///
    /// The engine keeps global state: only one run at a time (`RunResult::Busy` otherwise).
    RunResult run_engine(rust::Slice<const rust::String> args, const EventSink& sink);

    /// Ask the running `run_engine` to stop. Callable from any thread.
    void cancel_engine();
} // namespace nemesis::ffi
