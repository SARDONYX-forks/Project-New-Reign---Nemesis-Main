-- Convert hkxcmd style XML templates into the core templates read by Nemesis_Core_Engine.
--
-- The engine expects every vanilla behavior/character as Havok packfile XML (hk_2010.2.0-r1, the
-- format produced by hkxcmd) named `nemesis_<name>.nemx` next to the `.hkx` it replaces, plus
-- `meshes/nemesis_animationdatasinglefile.txt` and `meshes/nemesis_animationsetdatasinglefile.txt`.

-- Only behavior graphs and character files are patched by the engine.
-- `character assets` (skeletons) and project files are left to the game.
local function is_template_dir(dirname)
    dirname = dirname:lower()
    return dirname:startswith("behaviors") or dirname:startswith("characters")
end

-- @param src  directory that contains `meshes/` (e.g. d_merge_resource/xml/templates)
-- @param out  output directory (Skyrim `Data` or a staging directory); `meshes/` is created in it
-- @return     number of generated files
function generate(src, out)
    local src_meshes = path.join(src, "meshes")
    assert(os.isdir(src_meshes), src_meshes .. " not found")
    local out_meshes = path.join(out, "meshes")

    local count = 0
    for _, file in ipairs(os.files(path.join(src_meshes, "**.xml"))) do
        local dir = path.directory(file)
        if is_template_dir(path.filename(dir)) then
            local dest = path.join(out_meshes, path.relative(dir, src_meshes),
                "nemesis_" .. path.basename(file) .. ".nemx")
            os.mkdir(path.directory(dest))
            os.cp(file, dest)
            count = count + 1
        end
    end

    for _, name in ipairs({ "animationdatasinglefile", "animationsetdatasinglefile" }) do
        local file = path.join(src_meshes, name .. ".txt")
        assert(os.isfile(file), file .. " not found")
        os.cp(file, path.join(out_meshes, "nemesis_" .. name .. ".txt"))
        count = count + 1
    end

    return count
end
