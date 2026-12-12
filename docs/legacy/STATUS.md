# Текущее состояние Legacy

Обновлено: 2026-12-12. Источник статусов задач — [BACKLOG](BACKLOG.md). Исторические результаты — [EXPERIMENTS](EXPERIMENTS.md).

## Точка продолжения
**E009 исходники сохранены, AWAITING_CI. Ручной dispatch ещё не выполнен.** E008 CI PASS, аппаратный New Game/intro/дом и штатное завершение PASS; 5–6 FPS по владельцу (WineD3D 20–30, не контролируемое сравнение).
- legacy-opengl: `dfc55019582d319e9bfd64d6fe9482c4ad6f0752`. Родитель E008 `4597ee869faeea94d4922a53b3b8648ba7278fe1`; E009 commits `2ae6aabcf4644ee0ebcbb56d688e510db2dedf24` и `dfc55019582d319e9bfd64d6fe9482c4ad6f0752`. Workflow не изменён. [E009](experiments/E009.md), [ADR-004](decisions/0004-legacy-perf.md).
- PERF-002/003: умеренные логи, periodic FPS/CPU/GPU/RAM/SPLIT/LOADED, manifest source, скрытая 3D под New Game intro исключается только на actual Gl; A/B доступен. PERF-001/004: нужны измерения игровой сцены, снижение качества не принято, причинный bottleneck неизвестен.
- E008 rebuild [run 48926007159](https://github.com/Avukatum/NVForever/actions/runs/48926007159) success, workflow `3b65ccf448a67906b5f70736f2ec05d7f9cd6570`, artifact 16595989586, diagnostics 16597050387. Source атрибутирован по оставшемуся архиву и сообщению владельца; приложенный log сам SHA не содержит. Точная независимая сверка локального manifest пока недоступна.
- GL-009 прежняя fatal не повторилась; реальный texelFetch в GLSL и штатный exit. Визуальная приёмка, MSAA, вода, тени и дальнейшие T4–T7 pending. См. [E008](experiments/E008.md).
- Две ветки, открытых PR на момент проверки нет. CI-001/002 на следующем нужном dispatch. E008 rebuild: cold miss, shader 1m29s, build 21m59s, сохранено ~1.11 GB; ускорение не измерено. LOC/DISP и все отложенные задачи сохранены.

## Следующее действие
Владелец: [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) → main → experiment E009, source_sha пустой, use_cache=true, keep_debug_info=true. После CI сверить manifest с SHA выше и пройти [TESTING](TESTING.md). Не начинать E010 до анализа hardware. При CI failure записать первый error/run и исправить. Не считать статический осмотр компиляцией, CI — аппаратным PASS, а недоступные GPU timestamps — нулевой GPU нагрузкой.
