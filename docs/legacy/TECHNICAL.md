# Техническая архитектура и обратимость Legacy

Цель: wgpu GLES на аппаратном desktop GL с сохранением Vulkan, не отдельный новый рендерер. Точная исходная база и код в журналах; перед правкой сверять текущий SHA. Здесь реестр патчей/ограничений; статус работ только в BACKLOG. Подробные исходные анализы сохранены в [исходный TECHNICAL.md](archive/2026-12-12-pre-reorg/TECHNICAL.md).

| ID | Патч / область | Ограничение, восстановление и проверка |
|---|---|---|
| GL-001 | `e6e5ed8efd6f7fe08b32278009d5470c64184f0c`, bevy_pbr/src/ssao/mod.rs, finish guard только actual Gl | Стандартный SSAO не регистрируется; собственный NVF SSAO сохранён. Revert после корректной raw/gather семантики и всех трёх compute passes; GL-001-R. |
| GL-002 | `1422853d6760c205b12b0bd8a2814e01f8a69864`, blit_warm.rs | Проверка effective adapter/device RENDER_ATTACHMENT + BLENDABLE при alpha. R32Float ripple CPU upload и unfilterable sampling сохранены; проверять воду. Пропущенные keys возвращаются автоматически при capabilities. |
| GL-003 | `86b4da3652e3`, bevy_post_process bloom | Stock Rg11b10Ufloat, fallback RGBA16F если renderable/filterable/blendable; иначе не создаётся bloom. Проверить VRAM/качество, автоматический stock при capabilities. |
| GL-004 | `1049a696fb29`, GLES HAL | 64 slots, u64 dirty masks, stage limits min(device/combined/32); GLES/WebGL 16. Сверх вместимости явная ошибка, не panic. Проверить реальные layouts; revert с учётом const assertion. |
| GL-005 | `e7d638c0a6cd`, fallback/point shadows | Linux GL CubeArray min 12 layers/2 cubes из-за эвристики 6→Cube, обычный Cube 6, Vulkan min1. Проверить near/far/cache/VRAM; снять padding после исправления HAL. |
| GL-006 | `4c1c2277af09`, imagespace.rs, imagespace_blur_gl.wesl | GL only Gaussian flat blur; DOF, motion reprojection, photo bokeh, sharp foreground Pip-Boy недоступны. Non-GL и original passes сохранены. GL-006-R1–R4: восстановить реальные depth values/reversed-Z/sample0, MSAA/resize; вернуть все passes только после тестов. |
| GL-007 | `05167bf9a64c286147cbc734359e944e2430d293`, shadow sampling | Linux GL comparison-only PCF вместо PCSS/ALCS mixed. Нет blocker-dependent penumbra; GL-007-R, корректное разделение texture/sampler pairs/limits, сохранить сравнение и Vulkan. |
| GL-008 | `848125e3c5aa9a09ab5a43bad5f825f4a41dc5df`, D2Array allocations | Dummy/directional/spot padding учитывает GL cube heuristic. Проверять D2Array/D2/Cube, visual shadows/VRAM; убрать padding после корректного HAL target inference. |
| GL-009 | `74e372a7423220815cef32d34c0a3a9f2b3c14c4` + tests `98a83ddc1fcd758b606411fe7f70035296515949` | Desktop raw-only depth sampler, texelFetch, GL_NONE/NEAREST, D2/D2Array/MSAA; mixed/ES/Restrict/argument не поддержаны. Cross-stage samplerless/explicit conservative linkage check. Никакой фиктивной глубины; soft fade/water сохранены. См. ADR-003; аппаратная проверка обязательна. |

Обратимость: обычный отдельный revert/узкий патч с учётом зависимостей, не удалять исходные реализации, не отключать глобальную валидацию. Если появится новый обход — создать отдельную задачу восстановления в BACKLOG с критерием и обновить этот реестр.

## Локализация: точки исследования (E004, перепроверять)
`lang/ru.toml` UTF-8; `crates/fnv-util/src/words.rs` lookup/fallback; `engine/nvforever/src/setup.rs` и main.rs — NVF_CODE_PAGE/INI → heuristic → Steam; `crates/fnv-esm/src/text_guess.rs` ограничение FULL/NAM1/64KiB, compressed skipped, mixed/GBK возможный конфликт [гипотеза]. `engine/nvf-play/src/language.rs`, pause.rs, vector_font.rs — список языков, Sharp и Cyrillic. Не писать перевод заново без доказанного пробела; английские игровые данные не переводятся TOML. Точные ссылки/строки: архивный TECHNICAL, секция «Предварительный аудит следующей версии».

## Ненативный fullscreen
`engine/nvforever/src/window_mode.rs` варианты из physical modes и текущего размера, INI произвольный WxH; одного списка недостаточно. `upscaler.rs` Off/FSR/DLSS/SGSR2; Off не самостоятельный scaler. Исследовать camera target, render graph/blit, UI/mouse mapping; предпочтителен простой borderless internal render scaling без обязательного compute/FSR/DLSS. Сохранить Vulkan/native. 

## Quality и launcher
E005 CLI `--quality low` использует штатный preset после stored settings, явные CLI switches имеют приоритет, Vanilla отдельный look. Handoff не переносит одноразовый preset. E006 удалена лишняя диагностика Low по решению владельца; E007 actual Low подтверждён. Launcher и сборка — BUILD/TESTING, не дублировать команды здесь.

Источники исследования GL: архивный TECHNICAL и ADR-003, [UPSTREAM_ISSUES](UPSTREAM_ISSUES.md). Не заимствовать патчи иных версий Bevy вслепую; сохранить clean-room.

## E009: производительность (PERF-002/003/004)
[код] `menu_view.rs`: existing MenuHeld/MenuUiCamera + Last hold/First release, actual Gl, Intro::is_playing && !playing_script_film; `NVF_LEGACY_INTRO_3D=1` возвращает прежний путь. Не трогает Vulkan по умолчанию, PlayBink, декодер, ввод, audio, graphics preset. Возможен перенос shader warmup на первый видимый кадр; не обещать снижение затрат CPU всех систем. `perf_overlay/mod.rs` startup override SPLIT/LOADED только при явном NVF_LEGACY_PERF_DETAIL=1/0, без переменной штатный INI. Launcher: 5 s periodic log, source_sha/source_selection, RUST_LOG override. Отмена: env overrides либо обычный revert соответствующих двух коммитов; старый E008 SHA достижим. См. [ADR-004](decisions/0004-legacy-perf.md). Runtime pending.

## E012 — диагностика прозрачного прохода
[код] Ротация подробных batch-aligned групп, до 11 подробных + до 2 укрупнённых интервалов/view; dynamic GPU measurements только для последнего импорта, отдельный coverage/partition report. В штатном пути нет изменений отрисовки. Guard NVF_LEGACY_TRANSPARENT_DETAIL=0 возвращает normal SortedRenderPhase::render; NVF_LEGACY_FAST_FALLOFF=0 отдельно возвращает E010 shader math. Обычный Vulkan не включает launcher opt-ins. [ADR-007](decisions/0007-transparent-coverage.md), [E012](experiments/E012.md). CI/runtime pending.

## E013 — идентификация дорогих прозрачных вызовов
[код] PhaseItem.entity.1.id() — main entity; CPU mesh queues intentionally use PLACEHOLDER in entity.0. view_bits from retained_view_entity.main_entity. Process-local entity bits in diagnostic paths only. Hot ranking by valid conditional means >=5ms, one draw/instance, max 8 entity/camera pairs; current read-only object metadata at periodic report, no new GPU queries, no change to rendering. GPU timings/metadata asynchronous; projected AABB estimate cannot measure overdraw. Guard NVF_LEGACY_TRANSPARENT_DETAIL=0 or NVF_LEGACY_GPU_PASSES=0; revert E013 commits if needed. [E013](experiments/E013.md).
[наблюдение] E013 hardware regression: split.rs:541 calls Mesh::count_vertices() in MainWorld after Bevy 0.20.1 moved mesh CPU payload to RenderWorld; panic is expected for render-world-only usage. Mesh::indices() is also a panicking accessor. Use Mesh::try_attributes()/try_indices_option() and handle MeshAccessError, or omit CPU geometry counts. Keep AABB/metadata-only inspection; do not globally retain MAIN_WORLD on game meshes (memory/lifetime regression). E013 default report is blocked; E012 remains last stable hardware baseline. E014 regression test must exercise actual extracted mesh state, not just mocks. [E013](experiments/E013.md).


## E014 — безопасный доступ к Mesh в MainWorld

[документировано] `engine/Cargo.toml` закрепляет Bevy `=0.20.1`; `engine/Cargo.lock` также содержит `bevy_mesh 0.20.1`. В этой версии `Mesh::try_attributes()` и `Mesh::try_indices_option()` возвращают `Result` с `MeshAccessError::{NotFound, ExtractedToRenderWorld}`. `Mesh::take_gpu_data()` — публичный переход, используемый render extraction; `RenderMesh::take_gpu_data` делегирует ему. `RenderAssetPlugin` вызывает extraction для assets с usage ровно `RENDER_WORLD`; payload атрибутов/индексов после этого недоступен в исходном MainWorld mesh. `Mesh::primitive_topology()` читает скалярную metadata и остаётся доступен.

[решение] В MainWorld object diagnostics использовать только fallible API. Для доступных атрибутов число вершин считается как минимум длин атрибутов (семантика прежнего `count_vertices`); отсутствие атрибутов обозначается `unavailable:no_attributes`. Для индексов сохраняется `none` при отсутствии index buffer. После extraction обе величины получают явный статус `unavailable:render_world_extracted`. Topology, handle ID, material, AABB, transform и projected bounds продолжают формироваться независимо от CPU geometry.

[отвергнуто] Полностью убрать counts — безопасно, но теряет сведения там, где CPU copy доступна. Чтение `RenderAssets<RenderMesh>` из RenderWorld потребовало бы отдельного межмирового snapshot/синхронизации, не нужных для идентификации объектов. Глобально менять usage игровых meshes на `MAIN_WORLD | RENDER_WORLD` нельзя: это удерживает CPU payload и повышает расход памяти. `catch_unwind` не является исправлением.

[код] E014 source `a977e1cf2cc72e20c95b1b5887711ea1025ba47a`, `engine/nvforever/src/perf_overlay/split.rs`: безопасный geometry formatter + formatter object snapshot; три unit tests проверяют CPU-retained mesh, настоящий `Mesh::take_gpu_data()` переход для `RENDER_WORLD`-only mesh и сохранение material/AABB/transform details при недоступной геометрии. Поиск по диагностическому пути не выявил иных вызовов panicking `count_vertices()`/ `indices()`/ `attributes()`.

[ограничения] E014 не меняет shader, порядок отрисовки, прозрачность, тени, эффекты, quality, GL/Vulkan, локализацию, launcher, GPU query budget, build workflow/cache. Ограничение до 8 объектных пар сохранено. CI и аппаратная проверка ещё не выполнены; не считать E014 принятой до них. [E014](experiments/E014.md).
