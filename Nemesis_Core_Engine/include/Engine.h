#pragma once

#include <functional>

#include "Utilities/Algorithm.h"

namespace nemesis
{
    /// Returned by `RunEngine` when the run was aborted by an error (details are logged).
    inline constexpr int EngineErrorCode = -1;

    using ProgressCallback = std::function<void(unsigned int step, unsigned int max)>;

    /// Run the whole Nemesis engine with command line style arguments (see `NemesisInfo::PrintHelp`).
    ///
    /// `argv[0]` must be the path of the engine executable: `mods`, `behavior_templates`,
    /// `alternate_animations` and `scripts` are resolved relative to its parent directory.
    ///
    /// Returns 0 on success (or when only the help text was printed), `EngineErrorCode` on failure.
    ///
    /// When `progress` is set it receives progress updates instead of the `-pi` console indicator.
    int RunEngine(int argc, path_char* argv[], const ProgressCallback& progress = nullptr);
} // namespace nemesis
