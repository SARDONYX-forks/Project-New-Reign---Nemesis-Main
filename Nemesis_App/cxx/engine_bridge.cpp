#include "engine_bridge.h"

#include <atomic>
#include <mutex>
#include <string>
#include <vector>

#ifdef _WIN32
#include <windows.h>
#endif

#include "Engine.h"
#include "Logger.h"

#include "Utilities/OnScopeEnds.h"

#include "nemesis_app/src/engine.rs.h"

extern std::atomic_bool StopProcessFlag;

namespace nemesis::ffi
{
    namespace
    {
        std::atomic_bool IsRunning(false);
        std::atomic_bool IsCancelRequested(false);

        bool to_path_string(const rust::String& utf8, path_string& out)
        {
#ifdef _WIN32
            if (utf8.empty())
            {
                out.clear();
                return true;
            }

            int len  = static_cast<int>(utf8.size());
            int wlen = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, utf8.data(), len, nullptr, 0);

            if (wlen <= 0) return false;

            out.resize(static_cast<size_t>(wlen));
            return MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, utf8.data(), len, out.data(), wlen) == wlen;
#else
            out.assign(utf8.data(), utf8.size());
            return true;
#endif
        }
    } // namespace

    RunResult run_engine(rust::Slice<const rust::String> args, const EventSink& sink)
    {
        if (args.empty()) return RunResult::InvalidArgs;

        std::vector<path_string> path_args(args.size());

        for (size_t i = 0; i < args.size(); ++i)
        {
            if (!to_path_string(args[i], path_args[i])) return RunResult::InvalidArgs;
        }

        bool expected = false;

        if (!IsRunning.compare_exchange_strong(expected, true)) return RunResult::Busy;

        IsCancelRequested = false;
        nemesis::OnScopeEnds on_ends(
            []
            {
                {
                    std::scoped_lock<std::mutex> lock(Logger::LoggerMutex);
                    Logger::ConsoleSink = nullptr;
                }
                IsRunning = false;
            });

        {
            std::scoped_lock<std::mutex> lock(Logger::LoggerMutex);
            Logger::ConsoleSink = [&sink](std::string_view msg)
            {
                sink.on_log(rust::Slice<const std::uint8_t>(reinterpret_cast<const std::uint8_t*>(msg.data()),
                                                            msg.size()));
            };
        }

        nemesis::ProgressCallback progress = [&sink](unsigned int step, unsigned int max)
        { sink.on_progress(static_cast<std::uint32_t>(step), static_cast<std::uint32_t>(max)); };

        std::vector<path_char*> argv;
        argv.reserve(path_args.size() + 1);

        for (auto& arg : path_args)
        {
            argv.push_back(arg.data());
        }

        argv.push_back(nullptr);

        int result;

        try
        {
            result = nemesis::RunEngine(static_cast<int>(path_args.size()), argv.data(), progress);
        }
        catch (...)
        {
            result = nemesis::EngineErrorCode;
        }

        if (IsCancelRequested) return RunResult::Cancelled;

        return result == nemesis::EngineErrorCode ? RunResult::Failed : RunResult::Success;
    }

    void cancel_engine()
    {
        if (!IsRunning) return;

        IsCancelRequested = true;
        StopProcessFlag   = true;
    }
} // namespace nemesis::ffi
