-- Shared steps of the `build-app`, `build-core` and `build-havok` tasks (xmake/tasks/dev.lua):
--   1. build the target,
--   2. `xmake install -o <dir>` when `--install=<dir>` is given.
import("core.base.option")

function main(target)
    local xmake = os.programfile()

    cprint("${bright}==> build %s", target)
    os.execv(xmake, {"build", "-y", target})

    local installdir = option.get("install")
    if installdir then
        cprint("${bright}==> install %s to %s", target, installdir)
        os.execv(xmake, {"install", "-y", "-o", installdir, target})
    end

    cprint("${bright green}%s: done", target)
end