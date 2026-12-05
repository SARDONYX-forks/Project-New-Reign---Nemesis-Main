-- Vanilla Skyrim behavior templates (hkxcmd style XML) shared with d-merge.
-- Installed as Nemesis core templates: <installdir>/Data/meshes/**/nemesis_<name>.nemx
package("d_merge_resource", function()
    set_kind("library", { headeronly = true })
    set_homepage("https://github.com/SARDONYX-sard/d_merge_resource")
    set_description("Skyrim vanilla behavior XML templates converted to Nemesis core templates.")
    set_license("GPL-3.0")

    add_urls("https://github.com/SARDONYX-sard/d_merge_resource.git")
    add_versions("2026.07.04", "c4b118f689906cf33384c8e9e10a564ffac80fbe")

    on_install(function(package)
        import("nemesis.templates", { rootdir = path.join(os.scriptdir(), "..", "..", "..", "modules") })

        local out = path.join(package:installdir(), "Data")
        local count = templates.generate(path.join(os.curdir(), "xml", "templates"), out)
        print("generated %d Nemesis core templates", count)

        os.cp(path.join(os.curdir(), "xml", "templates", "LICENSE.md"), path.join(out, "meshes", "LICENSE-templates.md"))
    end)

    on_test(function(package)
        assert(os.isfile(path.join(package:installdir(), "Data", "meshes", "nemesis_animationdatasinglefile.txt")))
    end)
end)
