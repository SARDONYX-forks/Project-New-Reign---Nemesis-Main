-- Build everything (engine CLI, Havok converter, GUI):
--   xmake f -m release --toolchain=clang-cl --runtimes=MD -y && xmake
-- With embedded Python scripting (prebuilt CPython is fetched, nothing is compiled):
--   xmake f -m release --python=y -y
-- The GUI (Nemesis_App) is written in Rust and needs cargo.
--
-- `xmake install -o <dir>` lays out <dir> like the Skyrim `Data` directory (e.g. a Mod Organizer 2 mod):
--   <dir>/Nemesis_Engine/  executables (`mods`, `behavior_templates` are read next to them)
--   <dir>/meshes/          core templates (`--templates=y`)
set_project("Nemesis_Engine")
set_version("0.8.7")
set_license("GPL-3.0")

set_languages("c++23")

add_rules("mode.debug", "mode.releasedbg")

add_repositories("nemesis-repo xmake")
add_moduledirs("xmake/modules")
includes("xmake/tasks/templates.lua", "xmake/tasks/dev.lua")

option("python", function ()
    set_default(false)
    set_showmenu(true)
    set_description("Embed CPython to run user scripts in <exe_dir>/scripts/{start,end}")
end)

option("templates", function ()
    set_default(true)
    set_showmenu(true)
    set_description("Fetch d_merge_resource and install the core templates to <installdir>/meshes")
end)

set_prefixdir("/", {bindir = "Nemesis_Engine"})

if is_mode("release") then
    set_optimize("fastest")
end

includes("./xmake/rules/python_runtime.lua")
includes("./xmake/rules/core_templates.lua")
includes("./Nemesis_Havok")
includes("./Nemesis_Core_Engine")
includes("./Nemesis_App")
