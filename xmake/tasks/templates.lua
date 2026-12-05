-- Generate the core templates (`.nemx`) from a local directory of hkxcmd style XML.
-- `xmake install` already does this automatically from the `d_merge_resource` package
-- (see xmake/packages/d/d_merge_resource); this task is for local template development.
--
-- Usage:
--   xmake nemesis-templates --src=<dir containing meshes/> --out=<Data dir or staging dir>
-- e.g.
--   xmake nemesis-templates --src=D:/Programming/rust/d-merge/resource/xml/templates --out=./build/templates
task("nemesis-templates", function()
    set_category("plugin")

    on_run(function()
        import("core.base.option")
        import("nemesis.templates")

        local src = option.get("src")
        local out = option.get("out")
        assert(src and out, "--src and --out are required")

        local count = templates.generate(src, out)
        cprint("${bright green}generated %d template files in %s", count, path.join(out, "meshes"))
    end)

    set_menu({
        usage = "xmake nemesis-templates --src=<templates dir> --out=<output dir>",
        description = "Convert hkxcmd style XML templates into Nemesis core templates (.nemx).",
        options = {
            { nil, "src", "kv", nil, "Directory that contains `meshes/` with vanilla XML (e.g. d_merge_resource/xml/templates)." },
            { nil, "out", "kv", nil, "Output directory (Skyrim `Data` or a staging directory)." },
        },
    })
end)
