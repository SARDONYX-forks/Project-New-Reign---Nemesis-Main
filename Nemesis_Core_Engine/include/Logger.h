#pragma once

#include <mutex>
#include <filesystem>
#include <functional>
#include <string_view>


struct Logger
{
    static std::mutex LoggerMutex;
    static std::filesystem::path LoggerPath;

    /// Receives UTF-8 messages that would otherwise go to the console (`console_out = true`).
    /// Used by GUI front ends through the C API. When unset, messages are written to stdout.
    static std::function<void(std::string_view)> ConsoleSink;

    static void SetPath(const std::filesystem::path& path);
    static void Log(const std::string& msg, bool console_out = false);
    static void Log(const std::wstring& msg, bool console_out = false);
    static void ClearLog();
};
