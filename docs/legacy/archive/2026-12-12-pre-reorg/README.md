# NVForever Legacy Edition

## АКТУАЛЬНО — упрощённый запуск Legacy (2026-12-12)

[код] Номер experiment обязателен, source_sha необязателен. Для новой версии на [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) выбрать main, ввести только E009/E010/...; source_sha оставить пустым, use_cache и keep_debug_info оставить true. Workflow в начале job один раз получает точный SHA HEAD ветки legacy-opengl через GitHub API, проверяет 40 hex, передаёт его в checkout, сверяет фактический HEAD и записывает SHA и source_selection в manifest/log. При явном SHA используется именно он; ошибка разрешения/валидации останавливает сборку. Не подменять отсутствующий или неверный явный SHA новым. Cache key не изменён.

[правило для нового чата] При обычном новом эксперименте не требовать ввод SHA вручную; перед запуском проверить, что нужные изменения находятся в HEAD legacy-opengl и указать номер эксперимента. Для восстановления старой сборки обязательно найти фактический source_sha в manifest/EXPERIMENTS/STATUS/истории конкретного Actions run и дать владельцу точный 40-символьный SHA для ручного ввода. Не угадывать по текущему HEAD. Для точного повторения использовать также соответствующие параметры и при необходимости исторический workflow; E004–E007 и первоначальная E008 имеют прежние launcher/workflow. Re-run jobs с пустым source_sha может повторно разрешить уже другой HEAD: для воспроизводимости запускать новый dispatch с явным старым SHA. Если исходники изменены для исправления, это новая ревизия, а не воспроизведение старой.

[наблюдение] E008 rebuild [run 48926007159](https://github.com/Avukatum/NVForever/actions/runs/48926007159) completed/success; source 4597ee869faeea94d4922a53b3b8648ba7278fe1; workflow 3b65ccf448a67906b5f70736f2ec05d7f9cd6570; [архив 16595989586](https://github.com/Avukatum/NVForever/actions/runs/48926007159/artifacts/16595989586), 295665103 bytes; diagnostics 16597050387. Launcher fixture и shader regressions success; shader test 1m29s, build 21m59s, холодный cache miss; post-cache передано 1114476230 bytes (1.11 GB), post step success. Ускорение E009 ещё не измерено. GitHub API подтвердил наличие только main и legacy-opengl (четыре старые ветки удалены владельцем). Hardware E008 pending: не начинать E009 до результатов. Новую тяжёлую сборку только для проверки optional SHA не запускать; фактическое исполнение автоматического разрешения SHA предстоит проверить на очередном нужном run.


## АКТУАЛЬНО — BUILD-OPT-001 / E008 (2026-12-12)

[наблюдение] E008 [run 48922427347](https://github.com/Avukatum/NVForever/actions/runs/48922427347) completed/success, исходники `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`, workflow head `b63c5911f7b50a8752916118b5bb3e99e934fc3a`. Все шаги, включая GL-009 shader regression, прошли. 26m12s wall; shader test 1m40s; build 22m45s; target 7.9G; ELF 1500729048 bytes; rustc 1.100.1. Архив E008 отсутствует (владелец сообщил о случайном удалении; API показывает только diagnostics 16595775494). Аппаратного результата ещё нет.

[код] Инфраструктурная ревизия `4597ee869faeea94d4922a53b3b8648ba7278fe1` на legacy-opengl: только launcher и workflow triggers, без изменений игрового движка. Универсальный workflow main `5fdf63d24cee33c5603bc2ba1d2c1d9eb3986779`. Обе game-data-guard проверки success: runs 48925152687 и 48925269281; тяжёлый upstream CI не запущен. Подробности, правила кэша и восстановление — [BUILD-OPT-001](BUILD-OPT-001.md).

[план] Восстановить E008 новым ручным запуском [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), branch main, experiment=E008, source_sha=4597ee869faeea94d4922a53b3b8648ba7278fe1, use_cache=true, keep_debug_info=true. Это новая инфраструктурная ревизия E008, не E009; manifest должен содержать её фактический SHA. Первый запуск создаёт кэш; проверить run и post-cache, сохранить архив. После получения архивa — аппаратный E008 по TESTING.md. НЕ приступать к E009 до результата аппаратного теста. Старые записи ниже исторические; не требовать старых резервных веток и не редактировать YAML ради смены номера/SHA.


## Текущая версия — E008 source ready, CI/hardware pending

[код] E008 подготовлена, CI и аппаратный тест ещё не выполнены. Контрольная ветка `legacy-e007` проверена на `b25740438f52c1ca6b6050238759dc29286479e5`; рабочая `legacy-opengl` — `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`. Коммиты: GL-009 Naga/HAL `74e372a7423220815cef32d34c0a3a9f2b3c14c4`; shader regressions `98a83ddc1fcd758b606411fe7f70035296515949`; launcher `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`. Workflow main `f0ee6ced99bae3afeb84f6157c793acfc24c32e3` закрепляет точный E008 source. [Ручная сборка](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), main, keep_debug_info=true по умолчанию. Run ID появится после запуска владельцем; автоматический dispatch через подключённый GitHub недоступен.

GL-009: Naga/HAL direct raw-only depth fetch для desktop GL вместо отключения soft fade. Подробности — [TECHNICAL](TECHNICAL.md), [STATUS](STATUS.md), [HANDOFF](HANDOFF.md), [TESTING](TESTING.md). Старые записи ниже исторические. Не считать игру запущенной до hardware.

---

**Предыдущие записи ниже — исторические; актуальная информация E008 выше.**

## Текущая версия — E007: CI PASS, аппаратный New Game FAIL

[наблюдение] E007 CI [run 48874887139](https://github.com/Avukatum/NVForever/actions/runs/48874887139) completed/success, job 150300849592; все шаги (launcher fixture, GLES/Vulkan feature graphs, build, ldd, licenses/checksum, raw archive) success. Workflow head d58768302c7a7d475817e804300a8b14b3e4a022, source pin b25740438f52c1ca6b6050238759dc29286479e5. Архив [16570237577](https://github.com/Avukatum/NVForever/actions/runs/48874887139/artifacts/16570237577), 295659532 bytes, artifact digest sha256:3164e5a14d92b7caf7c7907c462f96e4828b32fe00c270484dcc54c3c780abe5. Diagnostics 16570137733. Не путать artifact digest с SHA256 внутреннего ELF. Ранее записанный локальный PASS без сохранённого подтверждения не считать установленным; CI fixture подтверждён независимо.

Следующий блокер GL-009 (raw depth в прозрачном PBR), см. [STATUS.md](STATUS.md), [TECHNICAL.md](TECHNICAL.md), [HANDOFF.md](HANDOFF.md). E008 ещё не реализована.

---

**Ниже — исторические записи до аппаратного теста E007; текущий статус указан выше.**

## Текущая версия — E007

[код] E007 source [b25740438f52c1ca6b6050238759dc29286479e5](https://github.com/Avukatum/NVForever/tree/b25740438f52c1ca6b6050238759dc29286479e5), ветка `legacy-opengl`. Контрольная `legacy-e006` закреплена на `2b333e128b5a38767c70984f29dbe76c6df21ddc`; E004/E005 не изменены. Main workflow commit `71c41d21ca773b49997e376d092de850a9a9fbbf` закрепляет точный E007 SHA. [Ручная сборка](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) — branch main, keep_debug_info=true по умолчанию. **E007 подготовлена к CI; сборка не запущена, Rust/WESL runtime и GPU ещё не проверены.** E006 CI success, но New Game FAIL; не повторять E006 вслепую.

GL-007/008 patches, полный уникальный журнал рядом с приложением. Начать с [STATUS.md](STATUS.md), [HANDOFF.md](HANDOFF.md), [BUILD.md](BUILD.md) и [TESTING.md](TESTING.md). GL-006-R1–R4, GL-007-R открыты P2; русский/кириллица и fullscreen обязательны.

---

**Ниже — исторические сведения предыдущих итераций; прежние пометки «актуально» и команды больше не являются текущей инструкцией.**

## Историческая версия — E006

[наблюдение] E006 CI [run #5 / 48866232724](https://github.com/Avukatum/NVForever/actions/runs/48866232724) completed/success, workflow e2ea576e47b366730a34bb71d7fb3879f4e0f276, source 2b333e128b5a38767c70984f29dbe76c6df21ddc. GitHub API подтвердил success всех шагов, включая проверку launcher, cargo build GLES+Vulkan, упаковку и загрузку raw tar.gz. [Архив](https://github.com/Avukatum/NVForever/actions/runs/48866232724/artifacts/16568060654) 295700360 bytes, digest sha256:5cf59da886ed0ee59a0ba483b42e03603b11f76858611172f507508bc3646e8c; [diagnostics](https://github.com/Avukatum/NVForever/actions/runs/48866232724/artifacts/16568010763). Владелец начал скачивание. Аппаратный тест E006, визуальная корректность, FPS и Vulkan regression ещё не проверены.

[план] Открыта отложенная задача **GL-006-R (P2, средний приоритет)**: восстановить DOF, motion blur, photo bokeh и размытие фона Pip-Boy с резким передним планом на аппаратном GL. Четыре подзадачи и критерии приёмки — [TECHNICAL.md#gl-006-r--восстановить-полноценную-постобработку-с-глубиной-в-opengl](TECHNICAL.md#gl-006-r--восстановить-полноценную-постобработку-с-глубиной-в-opengl). Вернуться после стабильного Vanilla/3D; не закрывать как решённую по успешному CI или обходу GL-006.

[решение] По просьбе владельца удалена дополнительная диагностика Low: [commit 2b333e128b5a](https://github.com/Avukatum/NVForever/commit/2b333e128b5a38767c70984f29dbe76c6df21ddc). Файл quality.rs восстановлен побайтно до E005 (blob 89f334fdd473ff395993db8aa100fcc3e6825737), в launcher удалён анализ журнала на Low confirmed/NOT confirmed. Причина Very High в E005 — пропущенный в команде флаг, а не установленный дефект пресетов. Штатный --quality low, исходное логирование E005, полный журнал, exit code и остальные исправления сохранены. Workflow закреплён на новом SHA; тест launcher и компиляция успешно выполнены в CI.

[код] E006 source [2b333e128b5a38767c70984f29dbe76c6df21ddc](https://github.com/Avukatum/NVForever/tree/2b333e128b5a38767c70984f29dbe76c6df21ddc) на legacy-opengl; E005 сохранена веткой legacy-e005 на ca6089c7be7cd72b38e49e718ce340f310b88395, E004 сохранена. Workflow main закрепляет E006, [manual dispatch](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), keep_debug_info=true по умолчанию. **E006 CI completed/success; hardware validation pending.** Коннектор не предоставляет workflow_dispatch; владелец запускает Run workflow на main. Не повторять E005 или старый Vulkan baseline без новой причины.

Канонический тест после CI: [TESTING.md](TESTING.md), в архиве `run-legacy-gl.sh`. Реестр обратимости и roadmap: [TECHNICAL.md](TECHNICAL.md).


Экспериментальная адаптация [NVForever](https://github.com/LootJunkieAzza/NVForever) для старых Intel GPU под нативным Linux. Это отдельное направление разработки, не официальный релиз upstream и не готовый порт. Оригинальные ресурсы Fallout: New Vegas пользователь предоставляет сам из законно приобретённой копии.

## Цель и границы

Аппаратный OpenGL через существующий GLES-бэкенд wgpu на Intel Haswell; 64-битный x86-64 движок, сохранение игровой механики, многопоточности и существующих оптимизаций. Стабильность и производительность важнее современных эффектов. Ориентир — производительность оригинальной игры, но обещать её нельзя без измерений. 64-битность снимает ограничение 32-битного адресного пространства, не гарантируя отсутствие других лимитов.

Не пишем движок с нуля, не переписываем рендерер целиком, не занимаемся nv-rs, DX11/DX12 и Windows-портом на текущем этапе. Wine служит только базой сравнения. Legacy не должен ломать Vulkan-путь.

## Документация (читать в этом порядке)

| Файл | Назначение |
|---|---|
| [STATUS.md](STATUS.md) | Текущая точка остановки, точная база, ближайшее действие |
| [HANDOFF.md](HANDOFF.md) | Промпт для нового чата и текущая точка продолжения |
| [BUILD.md](BUILD.md) | Облачная сборка, требования, артефакты и откат |
| [TECHNICAL.md](TECHNICAL.md) | Проверенные исходники, риски, дорожная карта |
| [TESTING.md](TESTING.md) | Аппаратные тесты, команды, критерии |
| [EXPERIMENTS.md](EXPERIMENTS.md) | История фактов, гипотез, решений, шаблон записи |
| [UPSTREAM_ISSUES.md](UPSTREAM_ISSUES.md) | Реестр общих дефектов и предложений для будущих GitHub Issues upstream |
| [../../AGENTS.md](../../AGENTS.md) | Правила работы будущих AI-сессий |

## Целевая система

Intel Core i7-4770HQ (Haswell, 4 ядра/8 потоков, AVX2, 2.2–3.4 GHz); 16 ГБ RAM; Intel Iris Pro 5200 / HSW GT3e, 40 EU, 128 МБ eDRAM, общая системная память. Дискретная GTX 1050 Ti сейчас недоступна. Экран 2880×1800, обычный режим 1920×1200; начальные тесты 1280×720. Ubuntu 26.10, GNOME/Wayland, Mesa 26.2.4, сообщённый OpenGL 4.6; драйвер Vulkan Haswell предупреждает о неполной поддержке. Windows 10 LTSC 2021 и WSL2 Ubuntu 26.04 доступны, но локальная компиляция исключена из-за места. Все характеристики — сообщённые владельцем, не измерения CI.

## Организация

Основная ветка содержит документацию, экспериментальные изменения изолируются от upstream. Источник истины — Git и журнал экспериментов, а не история чата. Каждый новый сеанс начинает с STATUS.md; каждое завершённое действие фиксируется в журнале. Документация на русском для владельца; код, имена веток и коммиты — обычный английский.

Оригинальные инструкции [CLAUDE.md](../../CLAUDE.md), [LEGAL.md](../../LEGAL.md), [LICENSE](../../LICENSE), [CONTRIBUTING.md](../../CONTRIBUTING.md) остаются применимы. Не публиковать игровые ресурсы, приватные данные и несанитизированные логи.
