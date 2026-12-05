-- Copy the embedded Python runtime (`python-standalone` package) next to the installed binary.
-- Does nothing unless the project is configured with `--python=y`.
--
-- Layout expected by `setup_python_config` (home = <exe_dir>/scripts):
--   windows: <exe_dir>/python3XX.dll, <exe_dir>/scripts/Lib, <exe_dir>/scripts/DLLs
--   posix:   <exe_dir>/libpython3.XX.so|dylib, <exe_dir>/scripts/lib/python3.XX
rule("nemesis.python_runtime", function()
    on_load(function(target)
        import("core.project.config")

        if config.get("python") and not target:is_plat("windows") then
            target:add("rpathdirs", "@loader_path")
        end
    end)

    after_install(function(target)
        import("core.project.config")
        import("core.project.project")

        local python = config.get("python") and project.required_package("python-standalone")
        if not python then
            return
        end

        local pyroot = python:installdir()
        local bindir = (target:kind() == "shared" and not target:is_plat("windows"))
            and target:libdir() or target:bindir()
        local home = path.join(bindir, "scripts")
        os.mkdir(home)

        if target:is_plat("windows") then
            os.vcp(path.join(pyroot, "python3*.dll"), bindir)
            os.vcp(path.join(pyroot, "Lib"), home)
            os.vcp(path.join(pyroot, "DLLs"), home)
        else
            local ver = python:version()
            local short = ver:major() .. "." .. ver:minor()
            os.vcp(path.join(pyroot, "lib", "libpython" .. short .. ".*"), bindir)
            os.mkdir(path.join(home, "lib"))
            os.vcp(path.join(pyroot, "lib", "python" .. short), path.join(home, "lib"))
        end
    end)
end)
