#pragma once

#include <stdexcept>
#include <string>

namespace nemesis
{
    struct Exception : std::runtime_error
    {
        Exception(const std::string& msg)
            : std::runtime_error(msg)
        {
        }
	};
}