# Текущее состояние Legacy

Обновлено: 2026-12-12. Источник статусов задач — [BACKLOG](BACKLOG.md). Исторические результаты — [EXPERIMENTS](EXPERIMENTS.md).

## Точка продолжения
**E008: CI PASS, аппаратный результат ещё не получен. Не начинать E009 до анализа hardware E008.**
- Рабочая ветка legacy-opengl: `4597ee869faeea94d4922a53b3b8648ba7278fe1` (проверена при миграции; сверять HEAD заново). main содержит документацию и workflow; текущий main SHA не записывается сам в себя.
- E008 rebuild [run 48926007159](https://github.com/Avukatum/NVForever/actions/runs/48926007159) completed/success, source `4597ee869faeea94d4922a53b3b8648ba7278fe1`, workflow `3b65ccf448a67906b5f70736f2ec05d7f9cd6570`. [Архив](https://github.com/Avukatum/NVForever/actions/runs/48926007159/artifacts/16595989586) 295665103 bytes; diagnostics 16597050387. Fixture и shader regressions success; shader test 1m29s, build 21m59s, cold cache miss, сохранено ~1.11 GB; ускорение не измерено.
- E007 hardware FAIL: New Game, intro 1–2 s, alpha blend pipeline rejected raw depth textureLoad (не доказан BIK crash). GL-007/008/005 диагностически не повторились; стабильной 3D нет. Подробности [E007](experiments/E007.md).
- GL-009 source patch: Naga/HAL raw-only desktop depth read; full mixed/ES/Restrict/argument не поддержаны. Не отключались soft fade/water. См. [TECHNICAL](TECHNICAL.md).
- Последние подтверждённые на момент миграции guards main 48928646596 и 48928625755 success (не Rust build). Две ветки, ранее резервные удалены. Новая docs-only ревизия не меняет SHA исходников E008.

## Следующее действие
1. Владелец тестирует скачанный E008 rebuild по [TESTING](TESTING.md#текущий-аппаратный-тест) и прикладывает полный уникальный .log из каталога приложения, этап и визуальное поведение.
2. Агент регистрирует результат в [E008](experiments/E008.md), обновляет BACKLOG/STATUS. При crash — найти первую новую существенную ошибку, сопоставить код точной ревизии и только затем выбрать E009. При PASS — продолжить проверку стабильной 3D, не объявлять все эффекты восстановленными.
3. Следующий необходимый dispatch: main, experiment, source_sha пустой (автоматическое разрешение ещё не проверено реальным пустым input). Проверить cache и manifest в рамках этого run, не запускать отдельный тяжёлый тест.

Никакого нового аппаратного результата в ходе реорганизации не получено; если пользователь предоставит лог, приоритет у этого факта. Все отложенные задачи — в BACKLOG, включая русский, fullscreen, эффекты, размер, Vulkan.
