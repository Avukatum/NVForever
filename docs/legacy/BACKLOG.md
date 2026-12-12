# Единый реестр задач Legacy

Единственный канонический статус работ. Идентификаторы GL/UP/E сохраняются; новые ID не переиспользовать. UP-001–007 — отдельные кандидаты для внешней передачи, см. [UPSTREAM_ISSUES](UPSTREAM_ISSUES.md); связанные работы Legacy перечислены здесь. E — эксперимент, не задача.

## Правила
P0 критический блокер; P1 обязательная функция/существенная проверка; P2 средний; P3 улучшение. Статусы: BACKLOG, READY, IN_PROGRESS, AWAITING_CI, AWAITING_TEST, BLOCKED, DONE, CANCELLED. BLOCKED всегда содержит условие/зависимость; DONE только с доказательством приёмки. Не стирать отменённое или выполненное: оставить строку либо перенести в закрытый раздел с ID/причиной/ссылкой. При новой задаче: ID, цель, приоритет, статус, зависимость, критерий, источник/доказательство; большие детали в отдельный документ по ссылке. Регистрировать немедленно, а не при смене чата. Приоритеты без явного решения владельца — инженерная оценка, могут быть уточнены; P2 GL-006-R/GL-007-R и обязательность LOC/DISP зафиксированы ранее.

## Открытые

| ID | P | Статус | Задача и критерий приёмки | Зависимость / доказательства |
|---|---|---|---|---|
| GL-009 | P0 | AWAITING_TEST | Raw-only depth load: New Game → intro → управляемая 3D, реальное создание alpha pipeline, отсутствие прежней fatal; проверить soft fade/частицы/воду и MSAA по отдельным тестам | E008 CI PASS, [STATUS](STATUS.md), [ADR-003](decisions/0003-raw-depth.md) |
| PLAY-001 | P1 | BLOCKED | Стабильный Vanilla/Low: повторный запуск, дом, внешний мир, save/load, длительная сессия, отсутствие GPU errors (T4–T7) | GL-009 и новые реальные P0 |
| LOC-001 | P1 | BLOCKED | Русские меню/настройки, выбор языка без ?, glyph fallback в Raster/Sharp, сохранение ru после рестарта, английский fallback | PLAY-001 базовая 3D; явный ru уже в launcher, визуально не подтверждено; UP-002 |
| LOC-002 | P1 | BLOCKED | Корректная кириллица ESM/DLC/диалогов, автоопределение CP1251/1252 в т.ч. смешанный load order, синтетические тесты; не путать перевод движка с переводом игры | PLAY-001 базовая 3D; явный CP1251 обход, UP-001 |
| DISP-001 | P1 | BLOCKED | Wayland fullscreen с реальным ненативным 3D target, 16:10 scaling, UI/mouse, без crop, persist и возврат в window/native; лог размеров, Vulkan не ломать | PLAY-001 базовая 3D; UP-003 |
| PERF-001 | P1 | BLOCKED | Low mapped rows, FPS/frametime/CPU/GPU/RAM в одинаковой сцене и разрешении, сравнение WineD3D; оценить Vanilla и Enhanced отдельно | GL-009/PLAY-001 (начать замеры при доступной 3D); E003 Vulkan baseline субъективно медленный, повтор отменён |
| REG-001 | P1 | BLOCKED | Тест Vulkan на поддерживаемом GPU: функциональность/графика/производительность, не считать SPIR-V compile runtime PASS | доступное оборудование и стабильная GL сборка; без повторного отменённого Vulkan baseline |
| GL-001-R | P2 | BLOCKED | Восстановить стандартный Bevy SSAO, 3 compute passes, правильное изображение, убрать GL-only guard только при проверке | PLAY-001; GL-009 raw-only недостаточен для всех путей; [TECHNICAL](TECHNICAL.md) |
| GL-002 | P2 | AWAITING_TEST | Проверить реальный R32Float ripple/water, capability warm filter, отсутствие blend/render errors; не отключать рабочую рябь | сцена с водой после GL-009; диагностический skip в E007 |
| GL-003 | P2 | AWAITING_TEST | Проверить bloom fallback RGBA16F (или отсутствие ресурса при недоступности обоих), яркость/многоуровневые mips и VRAM, stock format при наличии capabilities | 3D/Enhanced после PLAY-001 |
| GL-004 | P1 | AWAITING_TEST | Лимиты 32 на stage (если позволяет hardware), 17>16 устранено; проверить реальные PBR layouts и безопасное поведение при превышении | E006/E007 diagnostic PASS, 3D не проверена |
| GL-005 | P2 | AWAITING_TEST | CubeArray padding: корректные point near/far shadows, индексы/расход памяти, восстановить min=1 при исправлении HAL | E007 диагностический PASS; 3D/shadows |
| GL-006-R1 | P2 | BLOCKED | Вернуть depth of field, диалоги/VATS/прицеливание, правильный фокус, без ореолов | PLAY-001, GL-009; [TECHNICAL](TECHNICAL.md) |
| GL-006-R2 | P2 | BLOCKED | Вернуть depth-aware motion blur, reprojection, защита ближнего плана, повороты и on/off | PLAY-001, GL-009 |
| GL-006-R3 | P2 | BLOCKED | Вернуть photo bokeh prefilter/bokeh/fill, фокус/апертура | PLAY-001, GL-009 |
| GL-006-R4 | P2 | BLOCKED | Вернуть размытие мира за резким Pip-Boy/руками, корректное появление/закрытие | PLAY-001, GL-009 |
| GL-007-R | P2 | BLOCKED | Полноценный PCSS/ALCS blocker search, mixed raw/comparison sampler mapping, переменная penumbra; Vulkan неизменён | PLAY-001; E007 PCF fallback, UP-005 |
| GL-008 | P2 | AWAITING_TEST | Проверить D2Array dummy и directional/spot shadows, визуальные тени, расход памяти, снять padding после исправления HAL при необходимости | E007 diagnostic PASS; UP-006 |
| GL-010 | P2 | BLOCKED | Проверить пределы E008 raw-depth lowering (mixed/ES/Restrict/argument, query-only cross-stage, MSAA, water consumers); исправлять только реальную потребность, не выдавать универсальную поддержку | GL-009, PLAY-001; [ADR-003](decisions/0003-raw-depth.md) |
| BUILD-001 | P2 | BLOCKED | Измерить unstripped/strip-debug на копии, размер ELF/архива и качество backtrace; сохранить оригинал, без лишней сборки/скачивания | после текущей crash диагностики; E008 ELF ~1.5 GB |
| CI-001 | P2 | AWAITING_CI | Измерить первый полезный warm cache run vs E008 cold; hit/restore/save/build time/размер | следующая необходимая сборка, не отдельный запуск |
| CI-002 | P1 | AWAITING_CI | Подтвердить реальное автоматическое разрешение пустого source_sha, exact checkout и manifest source_selection; проверить YAML/actionlint при доступности | следующий нужный dispatch; explicit SHA E008 PASS |
| CI-003 | P2 | BACKLOG | Запуск scope-appropriate upstream CI перед релизом и когда затронуты соответствующие области; сохранить проверки лицензий/lock, не отключать без причины | подходящая ревизия, [BUILD](BUILD.md) |
| UPD-001 | P3 | BLOCKED | Проверить переход на свежую upstream базу с сохранением патчей, истории и регрессионных тестов | стабильный baseline, отдельное решение |
| UPSTREAM-001 | P2 | BACKLOG | Подготовить доказательства/минимальные reproducer, проверку дублей и актуальной версии для UP-001–007; отправлять только по поручению | [UPSTREAM_ISSUES](UPSTREAM_ISSUES.md) |
| DOC-001 | P1 | READY | Поддерживать единый реестр, проверять новые задачи и сохранение в GitHub в каждом сеансе; периодический аудит ссылок, статусов, ID | постоянный процесс, не закрывать как одноразовую работу |
 
## Завершённые / частично достигнутые подзадачи

| ID | P | Статус | Приёмка и доказательство |
|---|---|---|---|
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
