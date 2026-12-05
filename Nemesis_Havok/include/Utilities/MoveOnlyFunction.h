#pragma once

#include <functional>

// `std::move_only_function` (C++23) is not implemented by libc++ (macOS) yet.
// NEMESIS_FORCE_MOVE_ONLY_FUNCTION_POLYFILL tests the fallback with any standard library.
#if defined(__cpp_lib_move_only_function) && !defined(NEMESIS_FORCE_MOVE_ONLY_FUNCTION_POLYFILL)

namespace nemesis
{
    template <class Signature>
    using MoveOnlyFunction = std::move_only_function<Signature>;
} // namespace nemesis

#else

#include <cstddef>
#include <memory>
#include <type_traits>
#include <utility>

namespace nemesis
{
    template <class Signature>
    class MoveOnlyFunction;

    /// Minimal `std::move_only_function<R(Args...)>`: type erased, move only, non-const call.
    template <class R, class... Args>
    class MoveOnlyFunction<R(Args...)>
    {
        struct Base
        {
            virtual ~Base()                = default;
            virtual R Call(Args&&... args) = 0;
        };

        template <class F>
        struct Impl final : Base
        {
            F Func;

            template <class G>
            explicit Impl(G&& func)
                : Func(std::forward<G>(func))
            {
            }

            R Call(Args&&... args) override
            {
                return std::invoke(Func, std::forward<Args>(args)...);
            }
        };

        std::unique_ptr<Base> Ptr;

    public:
        MoveOnlyFunction() noexcept = default;
        MoveOnlyFunction(std::nullptr_t) noexcept {}

        template <class F>
            requires(!std::is_same_v<std::remove_cvref_t<F>, MoveOnlyFunction>
                     && std::is_invocable_r_v<R, std::decay_t<F>&, Args...>)
        MoveOnlyFunction(F&& func)
            : Ptr(std::make_unique<Impl<std::decay_t<F>>>(std::forward<F>(func)))
        {
        }

        MoveOnlyFunction(MoveOnlyFunction&&) noexcept            = default;
        MoveOnlyFunction& operator=(MoveOnlyFunction&&) noexcept = default;
        MoveOnlyFunction(const MoveOnlyFunction&)                = delete;
        MoveOnlyFunction& operator=(const MoveOnlyFunction&)     = delete;

        MoveOnlyFunction& operator=(std::nullptr_t) noexcept
        {
            Ptr.reset();
            return *this;
        }

        R operator()(Args... args)
        {
            return Ptr->Call(std::forward<Args>(args)...);
        }

        explicit operator bool() const noexcept
        {
            return Ptr != nullptr;
        }

        friend bool operator==(const MoveOnlyFunction& func, std::nullptr_t) noexcept
        {
            return !func;
        }
    };
} // namespace nemesis

#endif
