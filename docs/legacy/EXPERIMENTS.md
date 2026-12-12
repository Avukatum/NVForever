# Индекс экспериментов

Журналы по отдельным E, не канонический статус задач. Сохранять хронологию внутри E; новые записи append, ошибки исправлять отдельным уточнением. E008 актуальный на момент миграции; [STATUS](STATUS.md) — текущая точка.

- [E000](experiments/E000.md)
- [E001](experiments/E001.md)
- [E002](experiments/E002.md)
- [E003](experiments/E003.md)
- [E004](experiments/E004.md)
- [E005](experiments/E005.md)
- [E006](experiments/E006.md)
- [E007](experiments/E007.md)
- [E008](experiments/E008.md)
- [E009](experiments/E009.md)
- [E010](experiments/E010.md)
- [E011](experiments/E011.md)
- [E012](experiments/E012.md)
- [E013](experiments/E013.md)
- [E014](experiments/E014.md)
- [E015](experiments/E015.md)
- [E016](experiments/E016.md)
- [E017](experiments/E017.md)
- [Общие исторические записи](experiments/context.md)
- [Полный оригинал с исходным порядком](archive/2026-12-12-pre-reorg/EXPERIMENTS.md)

## Шаблон следующего эксперимента
Создать experiments/E<N>.md: дата, ID задач, цель/гипотеза, точные source SHA/workflow SHA, изменения/откат, Actions run/artifact, параметры, T0–T9 PASS/FAIL/UNTESTED по относящимся критериям, наблюдение/первая ошибка, вывод и следующий шаг. Не публиковать сырые логи. Обновить BACKLOG и STATUS; не переписывать все остальные файлы.

- [E018](experiments/E018.md) — AWAITING_CI: partial candidate, new owner architecture strategy; LOC-004, LR-005 classical highlight/zero-weight, PLAY-002 narrow cover, PERF-009 initial preview/slow-look coalescing, DDS trace removal. Full independent pipeline and real prewarm remain open.
