# Тестирование и приёмка

## Ручной запуск E024

**PLAY-004. Для игры с мышью убрать `NVF_PLAY_TEST_PIPELINE_LOG` и `NVF_PLAY_TEST_PIPELINE_DEFS` из окружения процесса.** Даже `=0` или пустая строка включают автоматическое прохождение. В этом режиме движок не захватывает мышь и автоматически отвечает на сюжетные меню. [Разбор причины](TECHNICAL.md#play-004-и-режим-unattended).

Если параметры задавались перед одной командой, в новом обычном запуске достаточно `./run-legacy-gl.sh`. Если они могли сохраниться в окружении, из распакованного каталога E024 запустить один раз так

```bash
env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS ./run-legacy-gl.sh
```

Команда действует только на этот процесс и его потомков. Для нестандартного расположения игры добавить обычный путь к игре последним аргументом. Сборку, профиль и кеши менять не нужно. Если ранее экспортировали другие тестовые переменные, команда `compgen -e | grep '^NVF_PLAY_TEST_'` в Bash перечислит их имена. Чтобы исключить все такие переменные только для запуска, в Bash можно выполнить `(unset "${!NVF_PLAY_TEST_@}" && ./run-legacy-gl.sh)`. Не включать `--auto-walk`.

**Короткая проверка управления.** На прежнем профиле открыть своё сохранение после пробуждения либо дождаться окончания сцены. Во время анимации камера управляется сценарием. После возврата камеры и снятия запрета движения проверить поворот в обе стороны, ходьбу, взаимодействие с предметами, возврат к игре из меню. Если открывается Vigor, меню должно ждать выбора игрока. Для полной приёмки один раз пройти до выхода в мир. Повторный запуск с тем же профилем проверить на коротком участке. Сохранить отдельную копию нужного `.nvfsave` перед началом новой игры. Последнее автосохранение могло снова оказаться в доме.

Проверить отсутствие `test aid NVF_PLAY_TEST_PIPELINE_LOG`, `test aid: menus and message boxes` и `test aid: closed menu` в обычном INFO-журнале. Фактический поворот мышью подтверждает игрок. Если он не работает и в чистом запуске, сохранить журнал, проверить фокус окна, режим захвата, возврат из меню и поступление движения по оси X. Не снимать штатные ограничения вступления.

### Подробный профиль при ручном управлении

Для записи проходов GPU достаточно следующей команды. Это отдельный диагностический прогон, при нормальной игре он не требуется.

```bash
env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS \
    NVF_LEGACY_GPU_PASSES=1 NVF_LEGACY_TRANSPARENT_DETAIL=1 \
    ./run-legacy-gl.sh
```

В строках `E024 diagnostics` проверить `timestamps_requested=true` и `recorder_plugin=true`. По желанию перед именем скрипта добавить `MESA_SHADER_CACHE_SHOW_STATS=true` для итоговых счётчиков дискового кеша Mesa. Эта переменная не управляет захватом мыши и не включает таймеры проходов. Полные списки определений конвейеров собирать отдельно в автоматическом режиме. Для сравнения времени кадра и проверки управления не использовать прогоны, в которых меню закрывались автоматически.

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


## E015 — Strict Vanilla Legacy
[план] Source `c7f9bc23e3ee6609c91fd9e422c1cf29249bfda6`. Owner starts full ci.yml on legacy-opengl, then one legacy-build.yml on main with experiment=E015, source_sha blank (expected exact HEAD above), use_cache/use_compiler_cache/keep_debug_info=true. Package shader step legacy_gl_depth imports production soft_fade via WESL and verifies desktop GLSL/SPIR-V absence of depth fetch, derivatives, length and smoothstep with no opt-in. Full CI fixture actual NIF fragment with fog/additive/transmission, representative non-bindless/non-tonemapped SDR/HDR; runtime/driver still untested. Exact launcher local mock and game-data-guard passed; not full CI.
After success unpack separately. From release directory with FalloutNV next to it:
```bash
grep -Fx 'source_sha=c7f9bc23e3ee6609c91fd9e422c1cf29249bfda6' manifest.txt &&
sha256sum -c SHA256SUMS.txt &&
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Default Legacy, no extra env needed. One target run: New Game, skip intro if convenient, reach house; after warmup look at same area with rays for ~30–60 seconds; move camera slightly if possible to observe intersections, authored angle, fog, opacity/overlap; exit normally and attach full unique nvforever-legacy-e015-*.log saved alongside executable. Record obvious visual issues relative to original (hard contact lines can be normal vanilla, not automatically regression). Check log renderer=Legacy and selected no-fade, then per-draw flags on both E014 objects NVF_LEGACY_NO_FADE present / NVF_SOFT_FADE absent. Global DEPTH_PREPASS may still appear and is correct. Compare wall ~175–185ms, transparent ~148–158ms, opaque ~24–25ms, two conditional means/n and coverage, FPS; don't sum unmatched samples. No mandatory Modern/Wine repeat. If needed for diagnosis only, NVF_RENDERER=modern restores old behavior in same binary; no Simple/Near-only. T0–T9 E015 hardware/visual gates pending.


## E018 — hardware test after CI/package PASS
```bash
grep -Fx 'source_sha=98fea73c5bf614b065961b19f3aa83252310de0b' manifest.txt &&
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Same Data path as usual (adjust if needed), 1280×800 windowed Vanilla Low ru. New Game, note film/room flash, doctor dialogue, reflectron stall, initial preview and sex/slider changes, normal exit after comparable steady views. Inspect highlights/normal/emissive/color/fog and Open/Take translations. Whole unique log, compare opaque/transparent/root wall and CPU separately. Optional only if needed A/B NVF_LEGACY_CLASSIC_LIGHT=0 (classic alone), NVF_LEGACY_SKIP_ZERO_LIGHT=0, NVF_LEGACY_CREATOR_COVER=0. No forced new Wine run. Subsequent coverage Goodsprings/exterior/interiors/Strip/combat/lights/water/particles/Pip-Boy/HDR/ImageSpace. Test compiled active shader definitions and actual path, not marker alone. T0–T9 not all passed by package.

## E021 — проверка на Iris Pro 5200

Из каталога распакованного архива рядом с каталогом игры FalloutNV выполнить одну команду. Если установка находится в другом месте, заменить только последний аргумент. Launcher сам проверяет SHA256SUMS.txt и пишет полный лог рядом с собой.

```bash
grep -Fx 'source_sha=dfe13be5e9cdef9a52d903537ed850c55f2af5d0' manifest.txt && MESA_SHADER_CACHE_SHOW_STATS=true ./run-legacy-gl.sh "$PWD/../FalloutNV"
```

1. Штатный Legacy GL, Vanilla Low, 1280×800, русский язык. Не очищать кэш. В новой игре отметить способ окончания ролика и видна ли комната до пробуждения. Отметить видимость зеркала и паузу в момент передачи.
2. Проверить первое появление лица в редакторе и изменения формы, цвета и пола. Сопоставить позу, глаза, кожу, волосы, экипировку и отсутствие пропавших частей.
3. Воспроизвести тяжёлый ракурс с лучами в доме. После прогрева удерживать камеру 30–60 секунд, затем немного переместить для проверки границ, перекрытий, яркости и мерцания. Выйти штатно.
4. Передать целиком `nvforever-legacy-e021-<дата>-<время>-<суффикс>.log` рядом с launcher, включая manifest, запуск и код выхода. Приложить краткие наблюдения о вспышке, зеркале, редакторе и прозрачности. Не включать игровые файлы.

Сравнивать LR-003 (пары и переключения, полное и частичное время), LR-005 (команды), PERF-009 (готовность и совпадение при первой специализации), общий GPU и длительность пауз по одинаковому участку. Отсутствие таймера не означает нулевую стоимость. Сравнение с оригиналом и проверка Vulkan остаются отдельными задачами.

## E024. Парная проверка в Goodsprings

[Архив E024](https://github.com/Avukatum/NVForever/actions/runs/49260275850/artifacts/16738287713) выпущен как артефакт CI. Парная проверка LAND на устройстве остаётся открытой. Перед серией открыть чистый терминал без переменных автоматизации [PLAY-004](#ручной-запуск-e024). Обычный запуск из распакованного каталога через `./run-legacy-gl.sh` открывает меню с кандидатом L и лёгким журналом. Параметр счётчиков кеша Mesa не требуется. Для возврата к R через меню подходит `NVF_LEGACY_SEPARATE_LAND=0 ./run-legacy-gl.sh`. Указание каталога игры первым аргументом сохраняется.

Для повторяемой серии задать переменную SAVE с абсолютным путём к **отдельной копии** файла Goodsprings с расширением .nvfsave. Запускать по очереди из каталога сборки. После строки `E024 stable` либо `E024 invalid window` игру можно закрыть обычным способом. Скрипт сам игру не закрывает. Запуск с конкретной копией проверен на тестовом исполняемом файле. Во всех трёх аппаратных сеансах E024 владелец начинал новую игру.

```bash
env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS NVF_LEGACY_COMPARE=R NVF_LEGACY_SAVE="$SAVE" ./run-legacy-gl.sh
env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS NVF_LEGACY_COMPARE=L NVF_LEGACY_SAVE="$SAVE" ./run-legacy-gl.sh
env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS NVF_LEGACY_COMPARE=P NVF_LEGACY_SAVE="$SAVE" ./run-legacy-gl.sh
```

Контроль D выбирается аналогично только при необходимости. При сравнении скрипт задаёт значения глубины, отдельного света земли, глобального классического света, LAND, Blend и подробности измерений согласно таблице. Проверяются SHA-256 копии, её доступность и аргументы. Подлинность и пригодность содержимого определяет движок. Ошибка загрузки с возвратом в меню исключает прогон. Не переносить сторонние тестовые переменные между запусками.

`E024 trial` означает начало наблюдения после принятия файла. Проверить `E024 diagnostics` и строки `window Begin`, `window Complete`, `stable`. Событие Begin требует не менее 5 с стабильности вне меню и паузы на улице, завершения загрузки и отсутствия очереди конвейеров. Сравниваются отпечаток отсортированных ячеек, число ссылок внешнего кольца, камера и её режим, поза относительно начала окна, FOV, размер, MSAA, синхронизация, ограничитель и идентификаторы погоды. Часы и ход смены погоды выводятся отдельно. Изменение позы сверх 1 единицы или 0,002 радиана, FOV сверх 0,0001 радиана либо потеря стабильности после Begin прекращает измерение. Предел ожидания первого видимого Playing — 300 с, затем до 90 с на стабилизацию и измерение. Не использовать неполные окна. Не приписывать прошедшему окну неизменность всех объектов и источников света.

Внутри окна сверить кадры с `role=outside`, `late_depth`, `land_base[lit,reference]`, `land_blend[lit,reference]`. Для L должны встретиться реально выданные команды lit, для R — соответствующие reference. При отсутствии целевой геометрии сравнение неопределённо. Строка `LAND specialization` может относиться к прогреву. В P дополнительно проверить `paired_depth_plus_opaque`, пропуски и число измерений. Для сравнения R/L при непредвиденном включении recorder проверить сохранённые настройки диагностики. Первые запуски с холодным кешем отделить от повторов.

### Один бинарник, один вопрос за сравнение

| Режим | Главная глубина | Раздельная земля | Измерения | С чем сравнивать |
|---|---|---|---|---|
| R, контроль | ранняя | прежняя | лёгкие | Общая точка отсчёта |
| L, кандидат | ранняя | специализированный свет | лёгкие | Только с R для проверки LAND |
| P, разбор | ранняя | как у R | подробные | Только с R для оценки влияния измерителей и состава нагрузки |
| D, только при спорном результате глубины | как в E023 при допустимом виде | как у R | лёгкие | Только с R, проверить фактический выбор позднего пути |

В E024 обычный запуск запрашивает L. Решение о его дальнейшем применении требует сравнения с R. R воспроизводит графическую политику контроля E023, не все условия его запуска. E021 не воспроизводится ни одним переключателем. Не суммировать эффекты разных пар.

1. Взять **одну неизменную копию** своего сохранения Goodsprings вне Git и каталога перезаписываемых autosave. Не править оригинал. Сравнить отпечаток файла, SHA программы, настройки и порядок плагинов. Использовать один профиль с одинаковыми настройками, не смешивать кэш приложения с Mesa. Опциональный прямой запуск `--play --load` поддерживается движком. Обычный Continue перезапускает процесс и может потерять параметры. Проверять в дочернем процессе, не выбирать другое сохранение по времени. При ручном тесте загрузить тот же файл, не двигаться и не открывать меню.
2. Зафиксировать P5200 GL, версию Mesa, 1280×800 фактического рендера, оконный Vanilla Low, MSAA 1, Fifo/VSync и ограничитель одинаковыми. Проверять положение, направление, FOV и вид камеры, погоду, освещение, игровое время и фазу симуляции. Для сравнения использовать один и тот же интервал игрового времени от загрузки. Указать питание и заметное изменение температуры или частот, если известно. Не форсировать новые частоты.
3. Первый прогон каждого варианта отметить как прогрев. Состояние неизвестного кеша помечать unknown. Не удалять обычные кеши владельца. Отдельная холодная серия, если понадобится, использует изолированные изначально пустые кеши приложения и Mesa с тем же сохранением и настройками. Холодный запуск не усреднять с тёплым.
4. После закрытия экрана дождаться стабильного состава графических ячеек, окончания массового spawn/fade и очереди конвейеров хотя бы 5 с. Сохранить отпечаток отсортированного набора ячеек и состояний вида, число видимых мешей, фактические партии, роли камер и активный путь. При потере стабильности прервать окно и записать причину. Если стабильности нет, это результат по загрузке, без вывода об устойчивой скорости.
5. Минимальный опыт — неподвижный уличный вид с землёй и растительностью в R и L после прогрева. Собирать от 30 с и минимум 200 целых интервалов на вариант, при сильной нестабильности остановить запись через 90 с с пометкой о недостатке данных. Для принятия изменения повторить в обратном порядке (R–L, L–R). Предпочтительна автоматизация существующим launcher без изменений игрового времени. Нет необходимости заново проходить вступление. Один P на той же сцене нужен для проверки нагрузки диагностики. При различии между R и P не корректировать время вычитанием «постоянной поправки».
6. Для лёгкого режима записать число интервалов First→First, продолжительность, медиану, p95/p99 по ближайшему рангу, максимум, средний FPS как n / секунды. При n < 1000 p99 считать описательным. Тяжёлые кадры внутри устойчивого окна не отбрасывать по длительности. Загрузку, смену камеры и первую минуту после перехода отмечать по событиям отдельно. Для профиля добавить CPU main/render/wait, шаги симуляции, GPU wall и корни на согласованных импортах, долю неполных пар и отдельные вложенные интервалы по видам. Не складывать параллельные потоки и вложенные метки. Присутствие LAND подтвердить по выбранным ключам и счётчикам в обоих вариантах, даже без GPU-запросов.
7. Проверить стыки многослойной земли, пятна света, нормали и блик, дорогу, декали и края растительности. Поворот и движение выполнять после измерения. Дом проверять отдельным сохранением или отдельным обычным запуском, искать изменение Opaque в том же диалоге при сопоставимом составе видов. Зеркало, смена лица, Vigor и выход с возвращением — функциональная приёмка перед закреплением результата, не обязательная часть каждого сравнения. Отдельно записать полную загрузку, худший кадр и задержки после снятия экрана.

### Критерии решения

Предложенные пороги — правила отбора экспериментов, не обещание скорости. Для двух пар считать разброс контроля как абсолютную разницу медиан R, делённую на их среднее. Принять L по производительности, если в обеих парах медиана длительности кадра уменьшилась больше чем на максимум из 5% и разброса контроля, p95 не вырос более чем на 5%, нет новых повторяемых фризов, потери качества или изменения объёма мира. Для запуска с VSync на потолке частоты преимущество по FPS не заявлять. При разном составе сцены, отсутствии целевых команд или противоречивых повторах результат не определён. При равенстве в пределах разброса на сопоставимых повторах оставить R, удалить бесполезную экспериментальную ветвь. При артефакте, пропуске меша, сбое GL/Vulkan или Modern откатить затронутый вариант независимо от времени.

Сопоставление с E021 требует тех же сохранения, камеры, фактических настроек, состояния кешей и общего внешнего либо проверенного одинакового измерителя. Если совместимый запуск невозможен, указать только исторический ориентир. Для сравнения с оригиналом см. [контракт изображения](experiments/E024/original.md). Устойчивые 60 FPS требуют полного кадра около 16,67 мс с контролем медленных кадров, одного среднего значения недостаточно.

### E024. Дом доктора Митчелла

Проверить отдельно от Goodsprings. Из меню открыть то же сохранение дома и воспроизвести тот же момент разговора с доктором. Удерживать ракурс около 60 с после стабилизации. Зафиксировать стадию диалога, видимость персонажа, FPS и медленные кадры. Если нужен второй прогон, использовать [подробный профиль при ручном управлении](#подробный-профиль-при-ручном-управлении). Для вступления отдельной серией сопоставлять один и тот же участок реплик от `00104BEF` до начала `00104BF7`. Длительность реплик ограничена, не пытаться искусственно растянуть их. Окно редактора, зеркало и свободную камеру считать отдельно.

Сохранить оба журнала. Сравнить CPU main/render/wait, GPU wall, пары depth и opaque для role=inside, число вызовов для NIF и материалов актёров, дополнительные виды и прозрачность. Счётчики материалов сами по себе не измеряют время персонажей. Режимы R/L предназначены для улицы, в диалоге автоматическое окно не формируется. В E023 ранняя глубина внутри дома уже применялась, прямого исправления регресса диалога в E024 пока не подтверждено.

### Как проверять следующую оптимизацию дома

[ТЗ E025](experiments/E025.md#приёмка-разработки) описывает будущий контроль одной и той же сцены и [условия решения](experiments/E025.md#решение-на-устройстве). Предложенные там новые переменные пока не поддерживаются в E024. Для имеющейся сборки использовать команды выше.

1. Сначала воспроизвести ручное управление. Подтвердить границы реплик и видимость окна, сравнить [участки E024](experiments/E024/hardware.md#диалог-с-доктором). Выход из диалога, поворот свободной камеры, приближение зеркала и редактор анализировать раздельно.
2. Для поиска причины использовать ограниченную выборку GPU. Записывать время всей прозрачности, число партий и смен целей, число валидных замеров материала и долю кадров с полным учётом преобразований. В качестве проверки влияния детализации в команде профиля заменить только `NVF_LEGACY_TRANSPARENT_DETAIL=1` на `0`. Показатели отдельной команды при этом могут исчезнуть. Сравнить время всего прохода и кадра.
3. Для оценки выигрыша менять один параметр, повторять в обратном порядке, фиксировать ракурс, настройки, свет, очередь материалов и готовность ресурсов. Использовать один покадровый измеритель в обеих версиях. Уличная автоматика E024 исключает интерьер. Если есть только периодические строки FPS, публиковать диапазон и медиану показаний без заявления о покадровых процентилях. Для полного кадра применять [критерии решения](#критерии-решения).
4. Проверить окно на светлом и тёмном фоне, контуры лица, блики, полупрозрачные слои, туман, наложение и поворот камеры. Сверить изображение с [оригиналом](experiments/E024/original.md). Убедиться, что нет потери управления или автозакрытия меню. Сохранять отдельные журналы каждого запуска.

## E025: сравнение в доме

После успешной сборки E025 и проверки PLAY-004 взять одну копию `.nvfsave` внутри дома доктора после возврата управления, с неподвижной камерой на окно. Запускать из каталога пакета, указав абсолютный путь к копии (например, присвоить его переменной SAVE в своей оболочке). Две команды, отдельные процессы, одинаковая копия и настройки:

```bash
env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS \
    -u NVF_LEGACY_COMPARE -u NVF_LEGACY_SAVE \
    NVF_LEGACY_HOME_TIMING=1 NVF_LEGACY_HOME_SAVE="$SAVE" \
    NVF_LEGACY_PREMUL_LIT=0 NVF_LEGACY_GPU_PASSES=0 NVF_LEGACY_TRANSPARENT_DETAIL=0 \
    ./run-legacy-gl.sh

env -u NVF_PLAY_TEST_PIPELINE_LOG -u NVF_PLAY_TEST_PIPELINE_DEFS \
    -u NVF_LEGACY_COMPARE -u NVF_LEGACY_SAVE \
    NVF_LEGACY_HOME_TIMING=1 NVF_LEGACY_HOME_SAVE="$SAVE" \
    NVF_LEGACY_PREMUL_LIT=1 NVF_LEGACY_GPU_PASSES=0 NVF_LEGACY_TRANSPARENT_DETAIL=0 \
    ./run-legacy-gl.sh
```

Не двигать камеру, не открывать меню до E025 HOME stable. Если окно invalid — сохранить лог и повторить с корректным видом. Сопоставить save SHA-256, E025 requested, E025 premul actual (control в 0 и lit в 1, одинаковые команды/роль/вид и число переключений), E025 HOME stable (p50/p95/p99/worst/over100ms). При нуле целевых команд результат не принимать. Повторить в обратном порядке при сигнале; пороги решения в [E025](experiments/E025.md#решение-на-устройстве). Отдельно обычный разговор, внешний мир, стекло и пересечения; подробный профиль отдельно с GPU_PASSES=1 и TRANSPARENT_DETAIL=1. R/L/P/D принудительно оставляет Premultiplied выключенным. Main package CI проверяет компиляцию и шейдерную матрицу; отдельные cargo test e025_ и Python mock из ТЗ остаются дополнительными. Никакого заявления о победе до hardware.
