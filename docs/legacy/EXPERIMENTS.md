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

- [E018](experiments/E018.md) — package PASS (49043518090), hardware PARTIAL PASS: no material FPS gain, classic marker absent, mirror 4.84s, initial cover 5.94s, Russian core prompts confirmed; owner visual report: mirror absent, coherent initial preview slower, room flash after skip remains. E019 source work READY.

- [E019](experiments/E019.md) — CI PASS 49050769102, hardware PARTIAL FUNCTIONAL PASS / PERFORMANCE FAIL: opaque 35.03–37.53ms vs E018 25.03–25.49ms; 16–17 FPS heavy, mirror/intro FAIL; E020 READY source work.

- [E020](experiments/E020.md) — CI PASS [49066139233](https://github.com/Avukatum/NVForever/actions/runs/49066139233), исходники `f46de80c8`. Аппаратная проверка частично пройдена. Ускорена непрозрачная геометрия, регресс прозрачности и задержки остаются.

- [E021](experiments/E021.md) — `dfe13be5e`, единая цель SDR и прогрев зеркала и редактора, CI PASS [49132549479](https://github.com/Avukatum/NVForever/actions/runs/49132549479), аппаратный PARTIAL PASS. Контроль E021 для E024.

- [E022](experiments/E022.md) — [CI PASS 49167215804](https://github.com/Avukatum/NVForever/actions/runs/49167215804), исходники `375273009`. Глубина отражений и масок, освещение мира и меню, прозрачность, прогрев и загрузка ячеек. Аппаратный PARTIAL PASS, подозрение на регресс.

- [E023](experiments/E023.md) — [CI PASS 49202925350](https://github.com/Avukatum/NVForever/actions/runs/49202925350), [архив Linux x86_64](https://github.com/Avukatum/NVForever/actions/runs/49202925350/artifacts/16714006958). Исходники `73213275e`. Глубина, освещение и прогрев. Hardware PARTIAL FUNCTIONAL PASS / PERFORMANCE FAIL; 5–11 FPS снаружи, контроль ранней глубины завершён: 7–16 FPS, E021 не восстановлена; E024 READY.

- [E024](experiments/E024.md) — [CI PASS 49260275850](https://github.com/Avukatum/NVForever/actions/runs/49260275850), исходники `94386db48`. Ранняя глубина и кандидат LAND. На P5200 GL получено 19–22 FPS в диалоге. [Три запуска](experiments/E024/hardware.md), один выход в мир. В двух профилях флаги трассировки отключили захват мыши. Команда исправлена, PLAY-004 и контроль LAND ожидают проверки.

- [E025](experiments/E025.md) — **техническое задание**. Первый опыт с освещением прозрачных материалов Premultiplied, контроль на прежней цели Linear. [Следующие методы](experiments/E025/methods.md). Код и сборка ещё не начаты.
