add_requires("exprtk =0.0.3", {configs = {header_only = true}})
add_requires("nlohmann_json 3.11.3")
if has_config("python") then
    add_requires("python-standalone 3.13.18") -- Prebuilt CPython: no source build on any platform.
end
if has_config("templates") then
    add_requires("d_merge_resource 2026.07.04")
end

target("Nemesis_Core_Engine_static", function ()
    set_kind("static")
    add_deps("Nemesis_Havok_static")

    add_packages("exprtk", "nlohmann_json", {public = true})
    if has_config("python") then
        add_packages("python-standalone", {public = true})
        add_defines("NEMESIS_ENABLE_PYTHON")
    end

    add_includedirs("include", {public = true})
    add_headerfiles("include/**.h")
    add_files("src/**.cpp|main.cpp")
end)

target("Nemesis_Core_Engine", function ()
    set_kind("binary")
    add_deps("Nemesis_Core_Engine_static")
    add_rules("nemesis.python_runtime", "nemesis.core_templates")

    add_files("src/main.cpp")
end)
