# Кандидаты для передачи upstream

Реестр внешней передачи, не второй backlog. Ни один кандидат не отправлен. Подробные исходные доказательства и проекты формулировок: [исходный UPSTREAM_ISSUES.md](archive/2026-12-12-pre-reorg/UPSTREAM_ISSUES.md). Целевой upstream: https://github.com/LootJunkieAzza/NVForever/issues ; для Naga/wgpu/Bevy проверять подходящий проект. Не создавать внешние issues без отдельного поручения.

| ID | Кандидат | Категория / доказательства | Связь |
|---|---|---|---|
| UP-001 | Russian game text may be decoded with wrong code page | Вероятный upstream bug, E003 mojibake, stock/current не воспроизведён | LOC-002 |
| UP-002 | Language picker displays question marks | Вероятный upstream bug, E003, glyph fallback гипотеза | LOC-001 |
| UP-003 | Lower fullscreen render resolutions unavailable on Wayland | Ограничение/feature request, E003 один physical mode | DISP-001 |
| UP-004 | Stale R32Float blit warm keys / format capabilities | Вероятная избыточная работа/совместимость, E004/E005, CPU ripple upload | GL-002 |
| UP-005 | PCSS/ALCS mixed sampler conflict on Naga GLSL | Legacy GL E006, PCF workaround E007; stock/current не подтверждён | GL-007-R |
| UP-006 | GLES HAL D2Array target heuristic | Legacy GL E006, E007 padding; причинность crash не доказана | GL-008 |
| UP-007 | Raw depth textureLoad rejected in GLSL | Известное ограничение Naga, E007 alpha blend crash; E008 patch CI PASS, прежний fatal не повторился hardware; visual pending | GL-009/010 |

| UP-008 | Russian settings text clipping / note budget | E008 1 label clipped, 19 notes exceed budget; probable UI/layout issue, stock/current not tested | LOC-003 |
| UP-009 | XRGD/XML/nav data warnings | E008 warnings, malformed original data vs engine handling not distinguished; candidate only if reproducible and functional impact | DATA-001 |
| UP-010 | GL Wayland only FIFO present mode | E008 effective surface capability, not demonstrated bug; verify wgpu/EGL upstream before reporting | DISP-002 |
| UP-011 | Hidden 3D rendered during intro | E008 camera released at New Game before intro, existing menu gate excludes film; probable upstream performance issue, E009 fork-only Gl guard implemented, measure and compare stock; no report sent | PERF-003/007 |

Статусы передачи: кандидат → проверка → готов → отправлен (issue URL) → исправлен/закрыт/дубликат. Сверить точную upstream базу, stock/current version, минимальный reproducer и существующие открытые/закрытые issues. Неизменённый код — свидетельство, не подтверждение stock runtime. Не смешивать Legacy-only и общий баг. Англоязычный отчёт: версия/SHA, OS/session/backend/GPU/driver, expected/actual, шаги, санитизированный excerpt, ссылки/ограничения. Не публиковать сырые логи или игровые данные. Новые UP-ID постоянны; связанная работа получает строку в BACKLOG. 
UP-007 связанные обсуждения: [wgpu #7361](https://github.com/gfx-rs/wgpu/issues/7361), [Bevy #21300](https://github.com/bevyengine/bevy/issues/21300), [wgpu #10878](https://github.com/gfx-rs/wgpu/issues/10878), [PR #11231](https://github.com/gfx-rs/wgpu/pull/11231), [Bevy #23061](https://github.com/bevyengine/bevy/issues/23061). Проверить актуальность перед передачей; не утверждать дубликат без проверки.
