# Тестирование и приёмка

## E009 — выполненный первый аппаратный тест
После CI PASS распаковать отдельно, в каталоге с executable, launcher и manifest:
```bash
grep -Fx 'source_sha=dfc55019582d319e9bfd64d6fe9482c4ad6f0752' manifest.txt &&
sha256sum -c SHA256SUMS.txt &&
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Если игра не соседняя, заменить последний путь фактическим корнем игры или Data. Один обычный запуск: дождаться меню, New Game, смотреть ролик (звук/плавность/letterbox), затем пропустить либо дождаться конца. Записать время от skip/end до видимой сцены, после стабилизации 30–60 s в доме (одинаковый ракурс/разрешение), отдельно 30 s поворотов/движения при доступном управлении; наблюдать графические дефекты, FPS, загрузку. Приложить colocated log и наблюдения. В логе source_sha, periodic `fps counter:`, SPLIT main/render/wait/GPU если доступно, LOADED; периоды перехода не смешивать со steady scene. CPU/GPU spans overlap; не складывать; `Not available` не ноль. GPU usage и GPU timestamp — разные величины.

Дополнительный A/B только если нужен после анализа первого лога: тот же бинарник, настройки/профиль, одинаковая длительность intro и ракурс; `NVF_LEGACY_INTRO_3D=1 ./run-legacy-gl.sh "$PWD/../FalloutNV"` возвращает hidden 3D в intro. Учитывать порядок запусков и cold/warm shader cache; сравнить повторно при необходимости, не выдавать эффект холодного старта за патч. `NVF_LEGACY_PERF_DETAIL=0` отключает диагностические SPLIT/LOADED rows в начале, для оценки overhead; `NVF_FPS_LOG=0` отключает periodic overlay log. `RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug'` возвращает подробную диагностику, в т.ч. GLSL, только при проблемах, не baseline. Не использовать `--log-frame-times` для baseline: меняет display sync. При необходимости отдельный запуск `NVF_PLAY_TEST_SAMPLE=5` для census/physics/mesh alloc; frame telemetry aid максимум 60 s со старта, не по умолчанию. WineD3D сравнивать в той же сцене/разрешении, сходных графических параметрах и с контролем warmup; не требовать немедленного отдельного теста. Enhanced и Vulkan — последующие проверки, не менять preset сейчас.

## E010 — следующий аппаратный тест
Решение владельца 2026-12-12: не требовать дополнительных запусков E009, в том числе A/B низких разрешений. Не считать отложенный A/B доказательством pixel-bound и не отменять DISP-001. После CI PASS распаковать E010 отдельно, из каталога с executable, launcher и manifest:
```bash
grep -Fx 'source_sha=9a8c994ac89c380d1a5028b1d4c130676817fb9e' manifest.txt &&
sha256sum -c SHA256SUMS.txt &&
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Если игра не соседняя, заменить последний путь фактическим корнем игры или Data. Один обычный запуск New Game/intro/дом, по возможности одинаковый этап/ракурс 30–60s после пробуждения. Сравнить с E009 L1047–1167 (5–6 FPS, GPU pass sum ~168–180 ms), main/render/wait, RAM, loaded; сравнение не контролируемое, если ракурс/этап/cache отличаются. Проверить восстановление камеры, визуальные дефекты, ввод и exit, приложить colocated log. E010 не изменяет графику/разрешение и не обещает FPS gain.
Новая строка `legacy gpu passes:` раз в NVF_FPS_LOG секунд (по умолчанию 5): import_window, imported, root_frames, record_to_import (не чистое время readback), measured_root_sum, frame_gpu_wall, top 12 roots, top 8 nested (not added). mean/max в ms, n — число измеренных кадров конкретного пути, не все кадры; missing=unavailable, реальный 0 допустим. Интервал относится к импорту, измерения могут запаздывать; сумма только измеренных root в каждом кадре, wall отдельно, nested не добавлять, uninstrumented/overlap/driver gaps possible. Не складывать CPU/GPU spans. В default launcher NVF_LEGACY_GPU_PASSES=1, NVF_LEGACY_PERF_DETAIL=1. NVF_LEGACY_GPU_PASSES=0 выключает только новый отчёт (старые timestamp queries и SPLIT сохраняются); NVF_LEGACY_PERF_DETAIL=0 выключает SPLIT/LOADED и его timestamp recorder при обычном legacy запуске (другие measuring aids могут включить), отдельный A/B только при необходимости и согласовании. NVF_FPS_LOG=0 выключает periodic logs, не гарантирует остановку существующих queries. Full video/intro A/B, Vulkan, visual GL restore остаются отдельными проверками. Если dominant pass не виден — проверить uninstrumented shared shadow, enc/gap и instrumentation overhead, не отключать качество вслепую.

## E008 — исторический аппаратный тест
Владелец скачивает именно E008 rebuild из [STATUS](STATUS.md), распаковывает отдельно. Из доступного для записи каталога с executable, launcher и manifest:
```bash
grep -Fx 'source_sha=4597ee869faeea94d4922a53b3b8648ba7278fe1' manifest.txt &&
sha256sum -c SHA256SUMS.txt &&
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Если игра не соседняя, заменить последний путь фактическим корнем игры или Data. Для следующих E брать фактический SHA из STATUS, не копировать E008 проверку. Launcher сам проверяет manifest/checksums, создаёт отдельный test-home-eNNN, hardware GL, Vanilla, Low, windowed 1280×800, MSAA 1, upscaler/frame-generation off, FPS, ru/CP1251, reports off. Не добавлять произвольные overrides. Лог mktemp `nvforever-legacy-eNNN-YYYYMMDD-HHMMSS-XXXXXX.log` **рядом с приложением**, полный stdout/stderr и exit code; не копировать длинный терминал в чат, приложить файл. Не коммитить сырой лог/личные пути.

Проверить Intel P5200 IntegratedGpu / GL, не llvmpipe/CPU; меню → New Game → intro → видимая управляемая 3D. Для GL-009 отсутствие прежней raw-depth fatal в alpha pipeline и прохождение прежней точки сбоя обязательны; отдельно наблюдать прозрачность/частицы/дым, тени и воду/SSR/refract, визуальный soft fade. Если crash — первая существенная ошибка, стадия, exit, лог; не повторять тот же тест без анализа. При успехе — лог, FPS, визуальное поведение, движение и последующие уровни. Vulkan runtime не повторять без согласования при недоступном GPU.

## Уровни успеха
| ID | Критерий |
|---|---|
| T0 | CI success, SHA256, manifest |
| T1 | Intel IntegratedGpu / Gl, аппаратный backend, не software |
| T2 | device, surface/present успешно |
| T3 | Видимый кадр и управляемое меню |
| T4 | New Game, intro, дом доктора Митчелла, текстуры, анимация и ввод |
| T5 | Внешний мир: ландшафт, свет, NPC, прозрачность, вода, тени |
| T6 | Независимое тестовое сохранение/загрузка и повторный запуск |
| T7 | Длительная игровая сессия, время и число вылетов |
| T8 | FPS/frametime/CPU/GPU/RAM, одинаковая сцена/разрешение, WineD3D сравнение |
| T9 | Vulkan runtime на поддерживаемом GPU, иначе UNTESTED |

Записывать PASS/FAIL/UNTESTED по каждому релевантному критерию, SHA, run, ОС/session/driver/backend, preset, разрешение, наблюдение и первый error. Успех T0 не подтверждает T1+, окно не подтверждает T4+. Не стирать старый профиль до завершения диагностики. Проверка Low: фактический preset/mapped rows и restart, не название в меню.

## Функциональные критерии
LOC-001/002: визуально русский пункт, меню/настройки, кириллица DLC/диалогов без mojibake, список языков Raster/Sharp, сохранение, английский fallback, автокодировка; отдельные синтетические тесты. Явные ru/CP1251 в логе не означают исправление. DISP-001: 800×500, 960×600, 1280×800, 1440×900, 1680×1050, 1920×1200 и native как предложенные варианты, реальный render target, аспект/UI/mouse, persist и window/native. GL восстановления: см. BACKLOG и TECHNICAL, проверять визуально, Vanilla/Enhanced и Vulkan отдельно. Не повторять отменённый Vulkan FPS baseline E003.

## При необходимости: preflight
```bash
echo "$XDG_SESSION_TYPE"
glxinfo -B
vulkaninfo --summary
```
Если утилит нет, не устанавливать и не запускать лишние тесты без необходимости; GLX не доказывает EGL. Для исторических запусков точные команды и исходные логи — [исходный TESTING.md](archive/2026-12-12-pre-reorg/TESTING.md).

## E012: прозрачный проход
Обычный launcher, существующий Data, прежние Vanilla/Low/1280×800/MSAA1. После intro/диалога удерживать сопоставимый ракурс дома около 60 с (дольше только если coverage недостаточен), проверить русский текст и визуальную компоновку settings, штатный exit. В `legacy gpu passes:` появились `transparent matched_parent` и `partition_sum` (условные средние на одних импортированных кадрах, расхождение диагностирует неполное измерение/границы/overhead), `transparent coverage` (измеренные уникальные run indices по view/total), `transparent detailed` (32 ranked labels max) и `transparent coarse` (8 max). r=0-of-N zero-based, items start..end exclusive, calls — draw-function calls, instances — сумма batch_range.len(), first — render entity ID; pipeline/draw IDs process-local. Нельзя считать coverage стабильной идентичностью объектов при движении/изменении состава, суммировать conditional means или прибавлять вложенные к root. Сравнить несколько стабильных окон, n/invalid pairs, root/wall/FPS. Если нужно отдельное A/B на том же E012: NVF_LEGACY_TRANSPARENT_DETAIL=0 ./run-legacy-gl.sh "$PWD/../FalloutNV"; оставить остальные параметры прежними. Fast falloff A/B отдельно при необходимости. Не отключать эффекты и не повторять старый Vulkan baseline. [E012](experiments/E012.md).

## E013 — объектная диагностика
Обычный launcher, 1280×800 Vanilla Low, прежний ракурс дома около 60 с; весь уникальный лог. Сопоставлять legacy transparent object с main_bits/view_bits в GPU report; до 8 пар, только одиночные calls=1 instances=1 с conditional mean >=5ms. Метаданные current_snapshot на момент отчёта, а не GPU record time; base_model — модель базовой записи, не гарантия фактической формы, projected_bbox_percent — оценка прямоугольника AABB, не fragment count. None/unavailable не считать нулём. Сравнить несколько окон, coverage, matched partition, root/wall, invalid pairs; проверить русский интерфейс/субтитры и штатный exit. Wine сравнение отложено владельцем; никаких дополнительных запусков оригинала. [E013](experiments/E013.md).

## E013 — known hardware blocker (do not repeat unchanged)
[наблюдение] E013 exact source `a8aaf06f3ffc26859acd0deb5a2adb3b72d1f3b0`, CI run 48986320215 PASS; hardware launch FAILs ~4.64s after intro skip when object diagnostics call `Mesh::count_vertices()` on a mesh already extracted to RenderWorld (panic at `perf_overlay/split.rs:541`). `Mesh::indices()` has the same unsafe contract. E013's default `NVF_LEGACY_GPU_PASSES=1` triggers the path. Do not ask the owner to rerun unchanged E013. Existing E013 binary can bypass the report with `NVF_LEGACY_GPU_PASSES=0`, but this is not a fix or new baseline. E012 remains last successful hardware baseline. E014 must pass a render-world-only mesh regression test and hardware New Game → opening → house → normal exit before it is considered usable. See [E013](experiments/E013.md).


## E014 — безопасная объектная диагностика Mesh

### CI и сборка
- Полный `ci.yml` запускать на ветке `legacy-opengl`: он должен выполнить Rust tests и clippy для изменённого crate `nvforever`; три новых unit tests находятся в `perf_overlay::split::tests`.
- Пакетную сборку запускать через `legacy-build.yml` с ветки `main`: `experiment=E014`, `source_sha` пустой (разрешить HEAD `legacy-opengl`), `use_cache=true`, `use_compiler_cache=true`, `keep_debug_info=true`.
- До аппаратного запуска сверить manifest `source_sha=f49f33819c0976f8e86dda597f45dc6161c9c5ad`, checksums и успешные CI jobs. Legacy build workflow сам по себе не запускает unit tests из `nvforever`; для них нужен `ci.yml`.

### Аппаратная приёмка
Обычный launcher без отключения диагностики: 1280×800, windowed, Vanilla Low, ru; `NVF_LEGACY_GPU_PASSES=1`, `NVF_LEGACY_TRANSPARENT_DETAIL=1`, `NVF_FPS_LOG=5`. Не использовать обход E013 `NVF_LEGACY_GPU_PASSES=0`.

New Game → вступление → начальная сцена → дом доктора Митчелла. После перехода удерживать сопоставимый стабильный ракурс около 60 с; приложить полный уникальный лог. Проверить отсутствие panic, наличие `legacy transparent object:` записей при наличии подходящих горячих объектов (до 8 пар; одиночные calls/instances, mean ≥5 ms), идентификаторы mesh/material и геометрию либо явный статус `unavailable:render_world_extracted`. Даже при недоступной геометрии запись должна сохранять материал, AABB, world position и projected bounds. Отсутствие подходящих объектов в выборке фиксировать как отсутствие выборки, а не как доказательство корректной идентификации. Проверить штатный exit code 0.

FPS/frametime сравнивать с E012 только после стабилизации в том же ракурсе и при тех же настройках; не делать выводов по короткому переходному периоду. Wine по-прежнему отложен.


### E014 CI attempt 1 and repeat
[наблюдение] Full ci.yml run [48990638470](https://github.com/Avukatum/NVForever/actions/runs/48990638470), exact legacy source a977e1cf2cc72e20c95b1b5887711ea1025ba47a: changes/core PASS; engine, engine-clippy, windows-clippy, tools and aggregate ci FAIL. Engine lib tests did not compile (E0252 duplicate RenderAssetUsages/Indices imports, E0433 missing PrimitiveTopology); the three new tests were NOT executed. Clippy also reported pre-existing E013 TransparentObjects query type complexity / log_gpu_passes 8 arguments and older imagespace blur_pass query type complexity. Root cargo-deny failed RUSTSEC-2026-0649/0650/0659 (serde_json 1.0.151; combined fixed version >=1.0.157) and yanked serde/serde_core/serde_derive 1.0.229; the engine advisory step was not reached. No hardware run or package.
[код] E014 corrective commit 4451c2c258aa412e7124422d00968116a93be519: remove duplicate imports, explicitly import bevy::mesh::PrimitiveTopology (verified v0.20.1 re-export); factor identical TransparentShape and BlurView tuples and group the three existing imported GPU diagnostic resources in ImportedGpuPasses SystemParam. No query/filter/access/order/shader/effect changes. Separate security commit 9618da8d8b3fae1ca001d55065cc1b7ee9db0fca: copy only serde/serde_core/serde_derive 1.0.230 and serde_json 1.0.157 package records including checksums from main da84181c000865c4cfba309b4b4624efc29f93fd into both Cargo.lock files; their new foldhash 0.2.0 and existing syn 3.0.6 dependencies already exist in both lockfiles. No dependency-wide update, advisory exemption, workflow, compiler flags or cache configuration changes. Lock resolution, new tests, Clippy, both advisory checks and release build remain UNTESTED on new SHA; lock changes may cause cache misses and are an explicit non-diagnostic security co-change to account for when comparing E012.
[план] New full ci.yml dispatch on legacy-opengl at 9618da8d8b3fae1ca001d55065cc1b7ee9db0fca; do not rerun old failed run (old SHA). Verify engine tests actually executed including the three E014 regression names, Linux/Windows Clippy and root/engine cargo-deny. Then run existing legacy-build.yml on main with experiment=E014, source_sha blank (expected 9618da8d8b3fae1ca001d55065cc1b7ee9db0fca), caches/debug enabled. Hardware only after successful checks and matching manifest. No new experiment number or Wine run.


### E014 CI attempt 2 and repeat
[наблюдение] Full CI attempt 2 [48995866088](https://github.com/Avukatum/NVForever/actions/runs/48995866088), exact source 9618da8d8b3fae1ca001d55065cc1b7ee9db0fca: changes/core/Linux engine-clippy/windows-clippy PASS. All three E014 regression tests PASS (mesh_geometry_summary_counts_available_cpu_geometry, mesh_geometry_summary_handles_mesh_after_actual_render_world_extraction, extracted_geometry_does_not_suppress_material_or_object_snapshot_details). nvforever lib: 3588 passed, 1 failed, 3 ignored; only minimap_render::tests::render_prepare::active_minimap_keeps_direct_sun_in_render_preparation_without_shadow_views failed. Root cargo-deny PASS, engine cargo-deny FAIL on yanked owned_ttf_parser 0.25.1 (through ab_glyph 0.2.32); later tools tests not reached. Panic/assertion text absent in CI log; no artifact/hardware.

[код] Corrective source f49f33819c0976f8e86dda597f45dc6161c9c5ad: static inspection found a definite fixture defect: GL-008 added mandatory Res<RenderAdapterInfo> to prepare_lights, but the unchanged upstream minimap fixture never inserted it (test blob matches the original base). Insert RenderAdapterInfo with Cpu/Noop metadata matching wgpu::Device::noop, retain all existing actual GPU uniform readback and shadow assertions. No production code, light/shadow settings or GL workaround changed. This is a confirmed missing resource, but the precise panic was not captured and fix remains to be verified. Engine lockfile only: copy main's ab_glyph 0.2.33 and owned_ttf_parser 0.25.3 package records (incl checksums), unchanged dependency names/ttf-parser 0.25.1, root lock unaffected; no cargo-deny exemptions or cache configuration changes. New SHA needs full CI, including remaining workspace tests and tools.

[план] Dispatch NEW full ci.yml on legacy-opengl at f49f33819c0976f8e86dda597f45dc6161c9c5ad; not Re-run failed jobs. Verify all tests (including minimap and E014), both Clippy jobs, both cargo-deny checks, Python tools tests. Then standard E014 legacy-build.yml on main, blank source_sha resolving expected f49f33819c0976f8e86dda597f45dc6161c9c5ad; caches/debug enabled. Hardware only after successful validation and exact manifest.


### E014 full CI accepted
[наблюдение] Full CI attempt 3 [49001640798](https://github.com/Avukatum/NVForever/actions/runs/49001640798) on exact source f49f33819c0976f8e86dda597f45dc6161c9c5ad, branch legacy-opengl: all seven jobs SUCCESS (changes, core, engine, engine-clippy, windows-clippy, tools, ci). nvforever lib: 3589 passed, 0 failed, 3 ignored; all three E014 regression tests and previously failing minimap render_prepare test explicitly PASS. Both cargo-deny checks: advisories, bans, licenses, sources OK; all six Python tool suites succeeded (57, 450, 212, 112, 8, 14 tests). Full locked workspace tests and both clippy jobs PASS. SEC-001 acceptance met for the identified advisories/yanked packages at this revision; GL-008 fixture fixed, hardware shadow acceptance still pending. No new code changes, no E014 package or hardware test yet.

[план] Full CI gate satisfied. Dispatch existing legacy-build.yml on main with experiment=E014, source_sha blank (expected resolved f49f33819c0976f8e86dda597f45dc6161c9c5ad), use_cache=true, use_compiler_cache=true, keep_debug_info=true. Verify release build/standalone tests/launcher/package, artifact and exact manifest/checksums before hardware. Use standard E014 launcher, stable same-scene E012 comparison and full unique log; no Wine. No further full CI rerun required unless source changes.


### E014 hardware result / E015 comparison
[наблюдение] Hardware E014 log (1213 lines, 2026-12-12): exact source f49f33819c0976f8e86dda597f45dc6161c9c5ad, binary/launcher checksums OK (L2–8); Intel Iris Pro P5200 GL 4.6 Mesa 26.2.4, 1280×800 windowed Vanilla Low, CP1251/ru, ten language ESPs, actual Low (L11–19,114–120,143–144). Intro skipped at 3.2s, 60 engine FPS, 3D restored (L318–335); house reached, object reports emitted, no ERROR/panic, exit 0 (L1211). E013 diagnostic crash fixed for observed path. All object rows report unavailable:render_world_extracted for CPU geometry, retain topology/material/AABB/reference/transform, no fabricated counts; 20 object rows across 14 GPU windows, 698 imported frames (sum), two rejected pairs L951; parent/partition mean within 0.01ms rounded, repeated 59/59 valid coverage (L955,980,1028,1048,1064). Later house windows L955–1064: transparent 148.02–158.19ms, opaque 24.36–25.03ms, root 174.62–185.09ms, wall 174.93–185.46ms, FPS ~5–6; not a controlled identical fixed camera (coverage/scene changes). Two single-call/single-instance pipeline 56 draws identified: indfxlightraysleft01.nif, ref 0x001062B8/base 0x000612C1, entity 2383v0; indfxlightrays01.nif, ref 0x001062B9/base 0x000612C0, entity 2384v0, both meshes/effects/ambient/industrial. Later windows first 83.23–93.24ms, second 54.77–59.42ms conditional means, n=1–5 each. L1048–1050: 88.63/59.42ms n=5 each, transparent 157.64ms, total measured roots 183.88ms; indicative ~80% root time, not exact sum of same-frame means. Both Add/unlit, depth_write=false, no normal map, 128×4 BC2 sRGB base texture, soft.x=160, noncanonical angle falloff, no refract/decal, flags BLEND_PREMULTIPLIED_ALPHA NVF_SOFT_FADE DISTANCE_FOG DEPTH_PREPASS TONEMAP_IN_SHADER NVF_LEGACY_FAST_FALLOFF. Second projected bbox ~83% (not actual coverage/overdraw); first unavailable, not zero. CPU/GPU usage load cannot be inferred from timestamps. Russian text verified in logs, visual parity, natural intro end, exterior, save/load, Vulkan untested. E014 now latest successful partial hardware baseline.

[план] E015: focus on the two additive unlit soft-fade light-ray materials, not generic renderer changes. Audit exact nif_material.rs specialization and nif_material.wesl soft_fade (L428–445), add_display/transmission, falloff, depth prepass GL raw-load and generated GLSL/driver path, raster area and overdraw. Soft_fade performs prepass_depth, world reconstruction, dpdx/dpdy/cross/length/dot and view-depth conversion per fragment. Strong candidate, not proven cause; full PBR shared shader, framebuffer reads/blend/driver and coverage remain alternatives. E011 canonical fast falloff does not bypass authored noncanonical falloff here. Prefer mathematically equivalent narrow optimization after proof, otherwise isolated reversible A/B for exact material class (e.g. diagnostic switch disabling only soft intersection or hiding only identified draws, one variable at a time; no permanent visual removal, retain near/angle/colour semantics for final path). Measure same scene/view, root/wall, matched coverage and identified objects, visual parity, full CI as appropriate. Do not global-disable soft fade, raw depth or lighting, no Wine yet. No E015 source implemented in this log review. PERF-008 cleanup remains final gate.


## E015 — Legacy Unlit Additive, isolated intersection variants
[план] Source `eba2b060bcd44ceb7936906c0267cfc3a25b3173`. First full ci.yml on legacy-opengl (Rust tests, clippy, deny; verify LR-001 tests), then legacy-build.yml on main with experiment=E015, blank source_sha resolving exact HEAD, use_cache/use_compiler_cache/keep_debug_info=true. Existing package shader step legacy_gl_depth also tests production soft_fade imported through WESL compiler, desktop GLSL/optional glslangValidator and SPIR-V; no GPU. Full CI shader fixture compiles actual additive fragment representative non-bindless without in-shader tonemap; exact E014 runtime GLSL, driver behavior and visuals still require hardware. No additional build solely to compare modes.
After CI/package success unpack separately; check manifest/checksums. In release directory with actual game root (change path only if necessary):
```bash
grep -Fx 'source_sha=eba2b060bcd44ceb7936906c0267cfc3a25b3173' manifest.txt &&
sha256sum -c SHA256SUMS.txt &&
NVF_LEGACY_UNLIT_ADDITIVE=near-only ./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Near-only is fastest algorithm candidate, not confirmed production mode. If hard-edged intersections or other visual issue, run the same binary with `NVF_LEGACY_UNLIT_ADDITIVE=simple`; if necessary baseline with `NVF_LEGACY_UNLIT_ADDITIVE=modern`. Default launcher remains Modern. Keep other settings and existing diagnostics unchanged; warm-up separately, 1280×800 windowed Vanilla Low ru, same camera in house ~30–60s after intro/transition. Observe rays near camera, floor/wall intersections, overlap, brightness, fog, Russian text and normal exit. If obvious regression or no selected route, report log before further runs. No mandatory repeat Wine now. Check LR-001 startup_mode and selected/fallback logs and actual shader defs of hot draws (where reported); selected log alone does not prove that these exact objects use the variant. If needed enable nvf_assets debug for specialization in a subsequent run; do not mistake fallback for measured optimization. Compare E014 175–185ms wall, transparent 148–158ms, opaque 24–25ms, both hot conditional means/n, coverage, FPS; don't add conditional means or claim controlled speedup from unmatched scene. Original visual parity is final gate, not pixel equality with Modern. Full T0–T9 acceptance not yet performed.
