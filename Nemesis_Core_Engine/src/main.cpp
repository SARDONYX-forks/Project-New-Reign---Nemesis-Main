#ifdef _WIN32
#include <windows.h>
#endif

#include "Engine.h"

// NOTE: Errors are reported through the log and the exit code stays 0 to keep the behavior that
// existing front ends (e.g. the Qt launcher) rely on: a non-zero exit code means a crash there.
static int to_exit_code(int result)
{
    return result == nemesis::EngineErrorCode ? 0 : result;
}

#ifdef _WIN32
int wmain(int argc, wchar_t* argv[])
{
    SetConsoleOutputCP(CP_UTF8);
    return to_exit_code(nemesis::RunEngine(argc, argv));
}
#else
int main(int argc, char* argv[])
{
    return to_exit_code(nemesis::RunEngine(argc, argv));
}
#endif
