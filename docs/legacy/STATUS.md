# Текущее состояние Legacy

Обновлено: 2026-12-12. Источник статусов задач — [BACKLOG](BACKLOG.md). Исторические результаты — [EXPERIMENTS](EXPERIMENTS.md).

## Точка продолжения
**E009 CI PASS, AWAITING_TEST.** [Run 48932251065](https://github.com/Avukatum/NVForever/actions/runs/48932251065), artifact 16599691869, diagnostics 16599835588. E008 CI PASS, аппаратный New Game/intro/дом и штатное завершение PASS; 5–6 FPS по владельцу (WineD3D 20–30, не контролируемое сравнение).
- legacy-opengl: `dfc55019582d319e9bfd64d6fe9482c4ad6f0752`. Родитель E008 `4597ee869faeea94d4922a53b3b8648ba7278fe1`; E009 commits `2ae6aabcf4644ee0ebcbb56d688e510db2dedf24` и `dfc55019582d319e9bfd64d6fe9482c4ad6f0752`. Workflow не изменён. [E009](experiments/E009.md), [ADR-004](decisions/0004-legacy-perf.md).
- PERF-002/003: умеренные логи, periodic FPS/CPU/GPU/RAM/SPLIT/LOADED, manifest source, скрытая 3D под New Game intro исключается только на actual Gl; A/B доступен. PERF-001/004: нужны измерения игровой сцены, снижение качества не принято, причинный bottleneck неизвестен.
- E008 rebuild [run 48926007159](https://github.com/Avukatum/NVForever/actions/runs/48926007159) success, workflow `3b65ccf448a67906b5f70736f2ec05d7f9cd6570`, artifact 16595989586, diagnostics 16597050387. Source атрибутирован по оставшемуся архиву и сообщению владельца; приложенный log сам SHA не содержит. Точная независимая сверка локального manifest пока недоступна.
- GL-009 прежняя fatal не повторилась; реальный texelFetch в GLSL и штатный exit. Визуальная приёмка, MSAA, вода, тени и дальнейшие T4–T7 pending. См. [E008](experiments/E008.md).
- Две ветки, открытых PR на момент проверки нет. E009 warm cache hit (~1063 MB), shader 16.16s, build 18m22s; auto source resolution и exact checkout подтверждены CI. Локальный manifest/контрольные суммы ещё не проверены. CI-001/002: детали [E009](experiments/E009.md). E008 rebuild: cold miss, shader 1m29s, build 21m59s, сохранено ~1.11 GB; E009 wall 20m49s против 25m53s E008 rebuild (-19.6%, разные SHA). LOC/DISP и все отложенные задачи сохранены.

[наблюдение] Аудит cache E009: exact hit и restore ~30s, 79 строк `Compiling` против 667 cold E008, в обоих 53 с локальным путём; pinned rust-cache исключает пакеты внутри engine root при cache-workspace-crates=false. E009 меняет только menu_view.rs, perf_overlay/mod.rs и launcher, однако снова компилирует vendored Naga/wgpu/Bevy и зависимые crates. Это не чистый benchmark; 18m22s release включает компиляцию и линковку, не выделять их длительность без timings. CI-004: кэш sccache добавлен в workflow main, v1 сохранён; AWAITING_CI. Первый нужный run формирует новый кэш, следующий измеряет warm hit. Аппаратная E009 остаётся следующим действием; E010 не начинать вслепую.

## Следующее действие
Владелец: скачать E009 из [run 48932251065](https://github.com/Avukatum/NVForever/actions/runs/48932251065), сверить manifest с SHA выше и пройти [TESTING](TESTING.md). Не начинать E010 до анализа hardware. При CI failure записать первый error/run и исправить. Не считать статический осмотр компиляцией, CI — аппаратным PASS, а недоступные GPU timestamps — нулевой GPU нагрузкой.
