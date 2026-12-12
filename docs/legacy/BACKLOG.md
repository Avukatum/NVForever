# Единый реестр задач Legacy

Единственный канонический статус работ. Идентификаторы GL/UP/E сохраняются; новые ID не переиспользовать. UP-001–011 — отдельные кандидаты для внешней передачи, см. [UPSTREAM_ISSUES](UPSTREAM_ISSUES.md); связанные работы Legacy перечислены здесь. E — эксперимент, не задача.

## Правила
P0 критический блокер; P1 обязательная функция/существенная проверка; P2 средний; P3 улучшение. Статусы: BACKLOG, READY, IN_PROGRESS, AWAITING_CI, AWAITING_TEST, BLOCKED, DONE, CANCELLED. BLOCKED всегда содержит условие/зависимость; DONE только с доказательством приёмки. Не стирать отменённое или выполненное: оставить строку либо перенести в закрытый раздел с ID/причиной/ссылкой. При новой задаче: ID, цель, приоритет, статус, зависимость, критерий, источник/доказательство; большие детали в отдельный документ по ссылке. Регистрировать немедленно, а не при смене чата. Приоритеты без явного решения владельца — инженерная оценка, могут быть уточнены; P2 GL-006-R/GL-007-R и обязательность LOC/DISP зафиксированы ранее.

## Открытые

| ID | P | Статус | Задача и критерий приёмки | Зависимость / доказательства |
|---|---|---|---|---|
| GL-009 | P0 | AWAITING_TEST | Raw-only depth load: Прежний fatal устранён на E008 (raw texelFetch в трёх variants, intro/дом/exit 0); проверить управляемость, визуальный soft fade/частицы/воду и MSAA | E008 CI PASS + hardware crash blocker PASS, [E008](experiments/E008.md), [STATUS](STATUS.md), [ADR-003](decisions/0003-raw-depth.md) |
| PLAY-001 | P1 | READY | Стабильный Vanilla/Low: повторный запуск, дом, внешний мир, save/load, длительная сессия, отсутствие GPU errors (T4–T7) | E008 дом достигнут; PERF-001 ограничивает комфорт, остальные T4–T7 pending |
| LOC-001 | P1 | READY | Русские меню/настройки, выбор языка без ?, glyph fallback в Raster/Sharp, сохранение ru после рестарта, английский fallback | E008 базовая 3D достигнута; явный ru уже в launcher, визуально не подтверждено; UP-002 |
| LOC-002 | P1 | READY | Корректная кириллица ESM/DLC/диалогов, автоопределение CP1251/1252 в т.ч. смешанный load order, синтетические тесты; не путать перевод движка с переводом игры | E008 базовая 3D достигнута; явный CP1251 обход, UP-001 |
| DISP-001 | P1 | READY | Wayland fullscreen с реальным ненативным 3D target, 16:10 scaling, UI/mouse, без crop, persist и возврат в window/native; лог размеров, Vulkan не ломать | E008 базовая 3D достигнута; UP-003 |
| PERF-001 | P1 | READY | Low mapped rows, FPS/frametime/CPU/GPU/RAM в одинаковой сцене и разрешении, сравнение WineD3D; оценить Vanilla и Enhanced отдельно | E008 5–6 FPS (владелец), WineD3D 20–30 без контролируемого сравнения; E009 unchanged Vanilla/Low and 1280×800; pending T8, [E009](experiments/E009.md) |
| REG-001 | P1 | BLOCKED | Тест Vulkan на поддерживаемом GPU: функциональность/графика/производительность, не считать SPIR-V compile runtime PASS | доступное оборудование и стабильная GL сборка; без повторного отменённого Vulkan baseline |
| GL-001-R | P2 | BLOCKED | Восстановить стандартный Bevy SSAO, 3 compute passes, правильное изображение, убрать GL-only guard только при проверке | PLAY-001; GL-009 raw-only недостаточен для всех путей; [TECHNICAL](TECHNICAL.md) |
| GL-002 | P2 | AWAITING_TEST | Проверить реальный R32Float ripple/water, capability warm filter, отсутствие blend/render errors; не отключать рабочую рябь | сцена с водой после GL-009; диагностический skip в E007 |
| GL-003 | P2 | AWAITING_TEST | Проверить bloom fallback RGBA16F (или отсутствие ресурса при недоступности обоих), яркость/многоуровневые mips и VRAM, stock format при наличии capabilities | 3D/Enhanced после PLAY-001 |
| GL-004 | P1 | AWAITING_TEST | Лимиты 32 на stage (если позволяет hardware), 17>16 устранено; проверить реальные PBR layouts и безопасное поведение при превышении | E008 diagnostic PASS, дом без прежней fatal; layouts вне дома pending |
| GL-005 | P2 | AWAITING_TEST | CubeArray padding: корректные point near/far shadows, индексы/расход памяти, восстановить min=1 при исправлении HAL | E008 диагностический PASS, дом; визуальные тени pending |
| GL-006-R1 | P2 | BLOCKED | Вернуть depth of field, диалоги/VATS/прицеливание, правильный фокус, без ореолов | PLAY-001, GL-009; [TECHNICAL](TECHNICAL.md) |
| GL-006-R2 | P2 | BLOCKED | Вернуть depth-aware motion blur, reprojection, защита ближнего плана, повороты и on/off | PLAY-001, GL-009 |
| GL-006-R3 | P2 | BLOCKED | Вернуть photo bokeh prefilter/bokeh/fill, фокус/апертура | PLAY-001, GL-009 |
| GL-006-R4 | P2 | BLOCKED | Вернуть размытие мира за резким Pip-Boy/руками, корректное появление/закрытие | PLAY-001, GL-009 |
| GL-007-R | P2 | BLOCKED | Полноценный PCSS/ALCS blocker search, mixed raw/comparison sampler mapping, переменная penumbra; Vulkan неизменён | PLAY-001; E007 PCF fallback, UP-005 |
| GL-008 | P2 | AWAITING_TEST | Проверить D2Array dummy и directional/spot shadows, визуальные тени, расход памяти, снять padding после исправления HAL при необходимости | E008 diagnostic PASS, дом; визуальные тени pending; UP-006 |
| GL-010 | P2 | BLOCKED | Проверить пределы E008 raw-depth lowering (mixed/ES/Restrict/argument, query-only cross-stage, MSAA, water consumers); исправлять только реальную потребность, не выдавать универсальную поддержку | GL-009, PLAY-001; [ADR-003](decisions/0003-raw-depth.md) |
| BUILD-001 | P2 | BLOCKED | Измерить unstripped/strip-debug на копии, размер ELF/архива и качество backtrace; сохранить оригинал, без лишней сборки/скачивания | после текущей crash диагностики; E008 ELF ~1.5 GB |
| CI-002 | P1 | AWAITING_TEST | Auto source resolution, exact checkout и source_selection=legacy-opengl-head подтверждены CI E009; сверить скачанный manifest; YAML/actionlint при доступности | [E009](experiments/E009.md), run 48932251065; explicit SHA E008 PASS |
| CI-004 | P2 | AWAITING_CI | Сократить повторную компиляцию локальных/vendored crates: проверить pinned rust-cache cleanup, Cargo fingerprints/mtime, immutable keys, критический путь --timings; сравнить sccache или корректный source-aware target cache. Критерий: подтверждённое сокращение wall time на очередных необходимых сборках при неизменных release/GL/Vulkan/валидации; измерить restore/save/size, сохранить откат и cold path | E009 20m49s vs E008 rebuild 25m53s; 79 Compiling lines vs 667, в обоих 53 с локальным путём; [E009](experiments/E009.md), [ADR-002](decisions/0002-build-infrastructure.md). Добавлен ограниченный sccache поверх v1, первый run заполняет, следующий warm run измеряет; [ADR-002](decisions/0002-build-infrastructure.md). Не запускать отдельные тяжёлые сборки без необходимости. |
| CI-003 | P2 | BACKLOG | Запуск scope-appropriate upstream CI перед релизом и когда затронуты соответствующие области; сохранить проверки лицензий/lock, не отключать без причины | подходящая ревизия, [BUILD](BUILD.md) |
| UPD-001 | P3 | BLOCKED | Проверить переход на свежую upstream базу с сохранением патчей, истории и регрессионных тестов | стабильный baseline, отдельное решение |
| UPSTREAM-001 | P2 | BACKLOG | Подготовить доказательства/минимальные reproducer, проверку дублей и актуальной версии для UP-001–011; отправлять только по поручению | [UPSTREAM_ISSUES](UPSTREAM_ISSUES.md) |
| DOC-001 | P1 | READY | Поддерживать единый реестр, проверять новые задачи и сохранение в GitHub в каждом сеансе; периодический аудит ссылок, статусов, ID | постоянный процесс, не закрывать как одноразовую работу |
 
| PERF-002 | P1 | AWAITING_TEST | Периодический FPS/frametime/CPU/GPU/RAM и split/loaded, provenance manifest, умеренный default log и opt-in shader dumps; сравнить cold/warm и одинаковые сцены без изменения preset | E009 launcher NVF_FPS_LOG=5, manifest fields, SPLIT/LOADED startup override, opt-in GLSL dumps; runtime/overhead pending, [E009](experiments/E009.md) |
| PERF-003 | P1 | AWAITING_TEST | Исследовать устранение невидимой 3D под полноэкранным вступлением GL; сохранить UI/звук/skip, корректно вернуть камеры, измерить плавность и задержку входа (cold shader compilation может сместиться); обратимый A/B | E009 reuse MenuViewPlugin, actual GL and New Game intro only, A/B NVF_LEGACY_INTRO_3D=1; visual/skip/first scene/warmup pending, [E009](experiments/E009.md) |
| PERF-004 | P1 | READY | Локализовать устойчивый bottleneck: main/render/wait/GPU timestamps, CPU preprocessing/clustering, Fifo, bandwidth/overdraw/size scaling, physics catch-up; затем узкие оптимизации без потери качества; ориентир WineD3D, не обещание | PERF-002; E009 SPLIT main/render/wait + GPU if supported, LOADED; no causal bottleneck established; [E009](experiments/E009.md) |
| PERF-005 | P2 | BACKLOG | Диагностика Linux GPU usage на Haswell: DRM fdinfo/sysfs доступность, честно показывать unavailable; отличать load от timestamp | E008 L481,26972; не делать root обязательным |
| PERF-006 | P2 | BACKLOG | Cold/warm shader compilation: измерить время, проверить composed cache / pipeline list / Mesa disk cache; не отключать warmup вслепую | E008 92 GLSL dumps, last link 04:13:19.497, composed 62 saved; GL driver pipeline cache unavailable |
| LOC-003 | P2 | READY | Русские строки settings: убрать clipping send-reports и превышение бюджета 19 notes; проверить фактическую ширину/16:10, не обрезать смысл | E008 L628–649; UP-008 кандидат |
| DATA-001 | P3 | BACKLOG | Проверить warnings XRGD mismatch 3 models, malformed game menu XML (7 warnings), nav unresolved links и empty game string; воспроизводить на чистых данных, не исправлять assets и не считать доказанным engine bug; GEOB metadata INFO не дефект без симптома | E008 L398,535–538,606–612; UP-009 кандидат при воспроизведении |
| DISP-002 | P2 | BACKLOG | GL Wayland surface сообщает только Fifo; проверить capabilities/EGL swap interval и возможность no-vsync без фиктивных present modes | E008 L659–660; PERF-004, UP-010 кандидат |
| PERF-007 | P2 | BACKLOG | Проверить видеодекодер/кадры и A/V pacing отдельно от 3D и shader compilation; метрики decoded/shown/dropped/late, если PERF-003 недостаточно | E008 intro slow по владельцу; PERF-003 |

## Завершённые / частично достигнутые подзадачи

| ID | P | Статус | Приёмка и доказательство |
|---|---|---|---|
| CI-001 | P2 | DONE | Первый полезный warm cache run измерен: E009 hit, ~1063 MB restored, shader 16.16s, build 18m22s vs E008 cold 1m29s/21m59s; сравнение разных source SHA, не чистый benchmark | [E009](experiments/E009.md), run 48932251065 |
| SETUP-001 | P1 | DONE | Форк, native build, GL device/surface, окно/меню достигнуты E003/E004; не утверждение стабильности будущих версий |
| GL-001 | P0 | DONE | Фатальный SSAO startup обход на GL-only подтверждён E007 log; полноценный эффект не закрыт (GL-001-R) |
| GL-006 | P0 | DONE | Flat blur fallback сохранил доступный путь, E007 startup прошёл этот блокер; все четыре визуальных эффекта открыты в GL-006-R1–R4, полноценная графика не проверена |
| GL-007 | P0 | DONE | E007 больше не показывает прежний mixed-sampler conflict; PCSS fallback, не визуальная приёмка, GL-007-R открыт |
| BUILD-OPT-001 | P1 | DONE | Параметризация/launcher/cache plumbing, две ветки; E008 explicit rebuild успешен, незакрытые проверки CI-001/002 отдельно |
| PACK-001 | P1 | DONE | Raw tar.gz без ZIP wrapper, colocated уникальный лог и mock exit/fixture подтверждены CI E008; размер ELF отдельно BUILD-001 |
| QUALITY-001 | P1 | DONE | Штатный --quality low и фактический Low в E007, лишняя диагностика удалена по решению владельца; измерение производительности PERF-001 |
| VK-BASE-REPEAT | P3 | CANCELLED | Владелец отказался от повторного Vulkan FPS baseline E003; числового FPS нет; не отменяет REG-001 |
| STOCK-GL-PROBE | P3 | CANCELLED | Старый необязательный пробный запуск готового stock бинарника не нужен для текущей гипотезы после собственной сборки; инженерное решение, вернуть только при обоснованном сравнении |

Источники миграции: [STATUS](archive/2026-12-12-pre-reorg/STATUS.md), [TECHNICAL](archive/2026-12-12-pre-reorg/TECHNICAL.md), [TESTING](archive/2026-12-12-pre-reorg/TESTING.md), [BUILD](archive/2026-12-12-pre-reorg/BUILD.md), [EXPERIMENTS](archive/2026-12-12-pre-reorg/EXPERIMENTS.md), [BUILD-OPT-001](archive/2026-12-12-pre-reorg/BUILD-OPT-001.md), [HANDOFF](archive/2026-12-12-pre-reorg/HANDOFF.md), [UPSTREAM](archive/2026-12-12-pre-reorg/UPSTREAM_ISSUES.md). Старые планы не являются текущими статусами. При обнаружении пропущенного пункта зарегистрировать его, а не скрывать. GL-010 и новые префиксы — нормализация реестра, не новые обязательства владельца сверх существующей области.
