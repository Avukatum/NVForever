# Дорожная карта

Здесь этапы и переходы; статусы отдельных работ только в [BACKLOG](BACKLOG.md), текущий шаг — [STATUS](STATUS.md).

| Этап | Результат / условие перехода | Задачи |
|---|---|---|
| M1 Базовая сборка и устройство | T0–T3, hardware GL и меню | GL-001/002, прежние E003/E004; достигнуты для прежних сборок, регрессии контролировать |
| M2 Базовая играбельность | Прежний crash устранён в E008; достичь T4–T7: intro, дом, мир, save/load, повторный запуск, длительная сессия | GL-009, GL-003–008, PLAY-001 |
| M3 Обязательная функциональность | Русский интерфейс/кириллица и ненативное fullscreen; отдельные обратимые патчи | LOC-001/002, DISP-001 |
| M4 Качество и производительность / Legacy Renderer | Самостоятельный путь с оригинальным визуальным эталоном; этапы LR ниже, измерить baseline, восстановить эффекты и проверить Modern/Legacy и GL/Vulkan | PERF-001–008, LR-001–007, GL-001-R, GL-006-R1–R4, GL-007-R, GL-003/005/008, REG-001 |
| M5 Поддерживаемость | Проверить обновление на свежую upstream базу, только после устойчивого baseline; подготовить проверенные предложения upstream | UPD-001, UPSTREAM-001 |
| Сквозной | Сборка, кэш, размер, диагностика и документация — не блокируют аппаратную проверку без причины | CI-001/002/003, BUILD-001, DOC-001 |

P0 предшествует функциональным улучшениям. Не запускать новую E до получения/анализа необходимого hardware результата предыдущей. M3 может готовиться изолированно после стабилизации, не жертвуя требованиями владельца. Производительность измерять при первой подходящей 3D-сцене, не ждать полного восстановления всех эффектов. E008 5–6 FPS: PERF-002/003/004 теперь ближайший шаг параллельно M2; не жертвовать обязательными LOC/DISP. Полное обновление upstream и регрессия Vulkan требуют отдельного обоснования/оборудования. При изменении этапов обновить зависимости задач; не переписывать исторические журналы.

[решение владельца 2026-12-12, уточнение] Перед финальным выпуском после достижения согласованного FPS и стабилизации — обязательный gate PERF-008: физическое удаление временной диагностики из release source tree (движок, vendored библиотеки, launcher и связанные build glue), сохранение диагностической ревизии в Git, аудит diff, A/B и CI; BUILD-001 — отдельная финализация размера. Одного отключения флагов/отдельного режима в том же бинарнике недостаточно. До этого сохранять инструменты и их реестр в TECHNICAL.

## M4 — последовательность Legacy Renderer (решение владельца 2026-12-12)
Подробные требования, риски и ТЗ E015 — [ADR-008](decisions/0008-legacy-renderer.md). Этапы не заменяют M2/M3, P0 и ранее согласованные обязательные функции. Статусы только в BACKLOG.

| Этап | Результат / gate | Задачи |
|---|---|---|
| LR1 | Legacy Unlit Additive: E015 Strict Vanilla без обоих искусственных fade; затем vertex angle, dedicated shader и исключение PBR; принять по ускорению и original parity | LR-001, PERF-004/002 |
| LR2 | Остальные Unlit: Opaque/Alpha/Multiply, дым, частицы, свечение; сохранить порядок и параметры | LR-002 |
| LR3 | Color pipeline: аппаратный blend, SDR/HDR, ImageSpace и copies по потребности | LR-003 |
| LR4 | Depth pipeline: depth test/write, выборочный prepass и readable depth по потребности | LR-004, GL-009/010 |
| LR5 | Legacy Lighting: opaque/alpha-test/transparent/character, исходное освещение и материалы | LR-005 |
| LR6 | World: terrain/water/environment, тени, отражения, LOD, culling/batching | LR-006 |
| LR7 | Интеграция независимого Renderer/API/Quality, миграция, Modern сохранён, fallback видим | LR-007, REG-001, PLAY-001, LOC/DISP |
| LR8 | Полное профилирование и сравнение FNV; финализация диагностики/размера, стабильность/память/энергия | PERF-001/002/004/005/006/008, BUILD-001, PLAY-001, REG-001 |

Не требовать завершения каждого широкого этапа для минимального зависимого технического решения: согласованное обратимое изменение по нужде допустимо с тестом. Не считать частичный route готовым Legacy Renderer; полная приёмка требует оригинальной визуальной/функциональной parity, проверки сравнимой производительности и сохранения Modern. WineD3D контролируемое сравнение отложено, не отменено.

[решение владельца 2026-12-13] После E016 аппаратного теста приоритетный аудит LR3 (hardware additive, per-pixel scene copy read, color conversions) допустим до завершения широких LR1/LR2. Фактическое профилирование определяет порядок остальных работ, этапы — области и критерии, не жёсткая очередь. После получения и анализа аппаратного результата E016 приоритетно рассмотреть LR-003: hardware additive blending, устранение попиксельного чтения копии непрозрачной сцены (view_transmission_texture) и избыточных цветовых преобразований. Порядок реализации уточнить по измерениям. Не считать линейное аппаратное сложение автоматически эквивалентным смешиванию в display values: проверять gamma/SDR/HDR, формат цели, насыщение, alpha, порядок и fog. Удалять копию/TransmissionAnchor только после аудита всех активных потребителей; воду, рефракцию, Modern и оригинальные эффекты сохранить. E016 не изменять до получения результатов аппаратного тестирования. [ADR-008 §24](decisions/0008-legacy-renderer.md#24-визуальная-эквивалентность-и-приоритет-профилирования).


## Пересмотр M4 (решение владельца E018, заменяет исторический порядок LR1→LR5)
1. LR-005: ordinary lit opaque/cutout first; direct light family, preserve original inputs, audit full ambient/direct/environment and compact lists vs clustered. Stage E018 classical highlight plus zero-contribution route; next independent shader/lighting function and minimal material/view ABI where measurements justify. Extend character/special materials after verification.
2. LR-001/002/005: dedicated material shader families and minimal layouts, vertex fog/angle/light on suitable geometry. Avoid double render/fallback ambiguity; prove exact active paths and measure whole frame.
3. LR-003: standalone SDR color path with hardware blend, target/tonemap/ImageSpace/consumer audit; preserve HDR and refraction. Prototype reversible target/resolve and original captures before removal of transmission copy. LR-004 depth and LR-006 world as evidence warrants.
4. PERF-009/PLAY-002 parallel: real prewarm/prefetch and partial FaceGen/replacement; initial cover not a cure. Preserve useful E018 fixes. One build per substantive batch, separate commits.
5. LR-007/REG-001: independent renderer/API/quality and original parity, exterior/Strip/combat/water/particles/Pip-Boy/HDR plus CPU and GPU percentile acceptance. PERF-008/BUILD-001 final cleanup.
