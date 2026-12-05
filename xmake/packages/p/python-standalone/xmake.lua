-- Prebuilt CPython from https://github.com/astral-sh/python-build-standalone
--
-- The `python` package of xmake-repo builds CPython from source on Linux/macOS, which is slow.
-- The `install_only` archives already contain headers, link libraries and the runtime (shared library +
-- standard library) for every platform, so nothing has to be compiled.
package("python-standalone", function()
    set_kind("library")
    set_homepage("https://github.com/astral-sh/python-build-standalone")
    set_description("Prebuilt, redistributable CPython for embedding.")
    set_license("PSF")

    local release = "20261201"
    local triples = {
        windows = { x64 = "x86_64-pc-windows-msvc" },
        linux = { x86_64 = "x86_64-unknown-linux-gnu", arm64 = "aarch64-unknown-linux-gnu" },
        macosx = { x86_64 = "x86_64-apple-darwin", arm64 = "aarch64-apple-darwin" },
    }
    local hashes = {
        ["x86_64-pc-windows-msvc"] = "f8d22ea1ca7274e0f48910911c0082b5b0562b1dd254d1aafa56887a2b4eee10",
        ["x86_64-unknown-linux-gnu"] = "74476ed07c13f985dec8d55715c71154c1b2e88c9bcd0ef3c3ed39e8e14fef0c",
        ["aarch64-unknown-linux-gnu"] = "2607b2f0e8ba0147d54cd84ae1f046d5acaadf3f0450322fac9e03b35e87d283",
        ["x86_64-apple-darwin"] = "2ed9f2af4634f6bf424ef4b0f931a8df5fca11c5f2bf102f1663b7c10dc5b423",
        ["aarch64-apple-darwin"] = "2b0c3a141c5af9ea19383ecfc42fd52158e9ef74cfdaf5a18050534436bf27b1",
    }

    local arch = os.arch()
    if arch == "arm64-v8a" or arch == "aarch64" then
        arch = "arm64"
    elseif arch == "x86_64" and is_plat("windows") then
        arch = "x64"
    end
    local plat = is_plat("windows") and "windows" or (is_plat("macosx") and "macosx" or "linux")
    local triple = triples[plat] and triples[plat][arch]

    if triple then
        add_urls("https://github.com/astral-sh/python-build-standalone/releases/download/"
            .. release .. "/cpython-$(version)+" .. release .. "-" .. triple .. "-install_only.tar.gz")
        add_versions("3.13.18", hashes[triple])
    end

    on_load(function(package)
        local ver = package:version()
        local short = ver:major() .. "." .. ver:minor()
        if package:is_plat("windows") then
            package:add("includedirs", "include")
            package:add("linkdirs", "libs")
            package:add("links", "python" .. ver:major() .. ver:minor())
        else
            package:add("includedirs", "include/python" .. short)
            package:add("linkdirs", "lib")
            package:add("links", "python" .. short)
        end
    end)

    on_install("windows|x64", "linux|x86_64", "linux|arm64", "macosx|x86_64", "macosx|arm64", function(package)
        os.cp("*", package:installdir())
    end)

    on_test(function(package)
        assert(package:has_cfuncs("Py_Initialize", { includes = "Python.h" }))
    end)
end)
