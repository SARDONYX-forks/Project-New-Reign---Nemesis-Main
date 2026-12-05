# TODOs

## Engine compatibility

- [ ] Old Nemesis (master, <= 0.84) mod patches are ignored by the new engine.
  - Directory: old `mod/<id>/` vs new `mods/<id>/`.
  - Markers: old `<!-- MOD_CODE ~id~ OPEN -->` / `<!-- ORIGINAL -->` / `<!-- CLOSE -->` vs new
    `<!-- MOD_CODE_OPEN ~id~ -->` / `<!-- MOD_CODE_ORIGINAL -->` / `<!-- MOD_CODE_CLOSE -->`
    (LineStream.cpp, ConditionSyntax.cpp). The patch model is the same.
  - Layout: the new ModClass only accepts `.nemx` files directly in the first sub directory; old
    `.txt` layouts are skipped silently (at least log them).
  - Decide: converter (old -> new) or a compatibility loader.
- [ ] No new-format behavior templates exist (`behavior_templates/<tmpl>/template_info.json` +
      `.nemx`). The old `behavior templates/` (87 `.txt`, `option_list.txt`) are incompatible, so FNIS
      lists (`FNIS_<dir>_List.txt`, AnimationRequestRepository.cpp) do not resolve to templates.
- [ ] `alternate_animations` and `behavior_templates` are not installed by `xmake install`.
- [ ] PCEA: see `target/fnis_pcea.md`.
  - ExAnimationProject::LoadExAnim swaps the stream modes (`ofstream` with `ios::in`,
    `ifstream` with `ios::out`): the ExAnimation files are never copied into a fresh directory.
  - No Papyrus/esp generation for ExAnimation (old `Nemesis_PCEA_Core`, `Nemesis PCEA.esp`).
  - FNIS PCEA2 packs: decide whether to read `FNIS_PCEA2\<n>_<name>\` as ExAnimation packs.

## Engine runtime

- [ ] An async Core hang was seen once; not reproduced.
- [ ] Repeated in-process engine runs from Nemesis_App (global state) are unverified.
- [ ] Full GUI end-to-end run (generate into the MO2 mod folder and test in game).

## Build / CI

- [ ] clang-cl ignores the xmake build cache (core/tools/clang_cl.lua): report upstream, or keep the
      object cache workaround of `.github/actions/xmake-cache` (`objects: true`).
- [ ] Check that the Windows object cache is effective on the second CI run.
- [ ] xmake-analyzer diagnostics (`unknown-package d_merge_resource`, unused require): handled
      elsewhere.
- [ ] Optional: `.clangd` `MissingIncludes: Strict` or a libc++ CI job to catch missing includes
      (`<cstdlib>`, `<iterator>` were only found by macOS CI).

## Docs

- [ ] README still describes the Qt5 GUI and the old build.
