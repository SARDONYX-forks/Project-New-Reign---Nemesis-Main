-- GUI (Rust + egui), statically linked with the engine through a cxx bridge (src/engine.rs, cxx/).
--
-- `xmake build Nemesis_App` builds the C++ libraries and then runs cargo, passing the libraries to link,
-- the engine include directories and the C++ compiler (see build.rs). On Windows the C++ code must use
-- the release DLL CRT (/MD) like Rust does:
-- configure with `-m release` or `-m releasedbg`.
target("Nemesis_App", function ()
    set_kind("binary")
    add_deps("Nemesis_Core_Engine_static")
    add_rules("nemesis.python_runtime", "nemesis.core_templates")

    -- The C++ side of the cxx bridge is compiled by cargo (build.rs), not by xmake (on_build below).
    -- It is listed here for compile_commands.json (clangd). The generated headers (`rust/cxx.h`,
    -- `nemesis_app/src/engine.rs.h`) are copied to target/cxxbridge-include by build.rs.
    add_files("cxx/*.cpp")
    add_includedirs("cxx", path.join(os.projectdir(), "target", "cxxbridge-include"))

    before_build(function (target)
        if not target:is_plat("windows") then
            return
        end

        for _, dep in ipairs(target:orderdeps()) do
            local runtimes = dep:runtimes()
            if runtimes ~= "MD" then
                raise("Nemesis_App: %s uses the %s CRT but Rust links /MD. Configure with `--runtimes=MD`"
                    .. " and `-m release` or `-m releasedbg`", dep:name(), tostring(runtimes))
            end
        end
    end)

    on_build(function (target)
        -- Static libraries in link order: dependents first.
        local libs = {}
        local linkdirs = {}
        local syslinks = {}
        local includedirs = {}
        local deps = target:orderdeps()

        for i = #deps, 1, -1 do
            local dep = deps[i]

            if dep:kind() == "static" then
                table.insert(libs, path.absolute(dep:targetfile()))
            end

            for _, dir in ipairs(table.wrap(dep:get("includedirs"))) do
                table.insert(includedirs, path.absolute(dir, os.projectdir()))
            end

            for _, pkg in ipairs(dep:orderpkgs()) do
                for _, name in ipairs({"includedirs", "sysincludedirs"}) do
                    for _, dir in ipairs(table.wrap(pkg:get(name))) do
                        table.insert(includedirs, path.absolute(dir))
                    end
                end
                for _, dir in ipairs(table.wrap(pkg:get("linkdirs"))) do
                    table.insert(linkdirs, path.absolute(dir))
                end
                for _, link in ipairs(table.wrap(pkg:get("links"))) do
                    table.insert(syslinks, link)
                end
                for _, link in ipairs(table.wrap(pkg:get("syslinks"))) do
                    table.insert(syslinks, link)
                end
            end
        end

        -- --locked: fail instead of silently updating Cargo.lock.
        local cargo_args = {"build", "--locked", "--manifest-path", path.join(target:scriptdir(), "Cargo.toml")}
        local profile = "debug"
        if not is_mode("debug") then
            table.insert(cargo_args, "--release")
            profile = "release"
        end

        local envs = {
            NEMESIS_LINK_LIBS = table.concat(libs, ";"),
            NEMESIS_LINK_DIRS = table.concat(table.unique(linkdirs), ";"),
            NEMESIS_SYS_LIBS = table.concat(table.unique(syslinks), ";"),
            NEMESIS_INCLUDE_DIRS = table.concat(table.unique(includedirs), ";"),
        }

        -- Compile the bridge with the compiler of the engine (cc crate reads CXX).
        local cxx = target:tool("cxx")
        if cxx then
            envs.CXX = cxx
        end

        -- cargo tracks its own sources and the libraries (rerun-if-changed): always let it decide.
        os.vexecv("cargo", cargo_args, {envs = envs})

        local exe = "Nemesis_App" .. (target:is_plat("windows") and ".exe" or "")
        local built = path.join(os.projectdir(), "target", profile, exe)
        os.mkdir(path.directory(target:targetfile()))
        os.cp(built, target:targetfile())
    end)
end)
