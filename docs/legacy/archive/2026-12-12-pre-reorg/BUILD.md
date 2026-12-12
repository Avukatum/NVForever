# Сборка без локального Rust: GitHub Actions

## АКТУАЛЬНО — упрощённый запуск Legacy (2026-12-12)

[код] Номер experiment обязателен, source_sha необязателен. Для новой версии на [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) выбрать main, ввести только E009/E010/...; source_sha оставить пустым, use_cache и keep_debug_info оставить true. Workflow в начале job один раз получает точный SHA HEAD ветки legacy-opengl через GitHub API, проверяет 40 hex, передаёт его в checkout, сверяет фактический HEAD и записывает SHA и source_selection в manifest/log. При явном SHA используется именно он; ошибка разрешения/валидации останавливает сборку. Не подменять отсутствующий или неверный явный SHA новым. Cache key не изменён.

[правило для нового чата] При обычном новом эксперименте не требовать ввод SHA вручную; перед запуском проверить, что нужные изменения находятся в HEAD legacy-opengl и указать номер эксперимента. Для восстановления старой сборки обязательно найти фактический source_sha в manifest/EXPERIMENTS/STATUS/истории конкретного Actions run и дать владельцу точный 40-символьный SHA для ручного ввода. Не угадывать по текущему HEAD. Для точного повторения использовать также соответствующие параметры и при необходимости исторический workflow; E004–E007 и первоначальная E008 имеют прежние launcher/workflow. Re-run jobs с пустым source_sha может повторно разрешить уже другой HEAD: для воспроизводимости запускать новый dispatch с явным старым SHA. Если исходники изменены для исправления, это новая ревизия, а не воспроизведение старой.

[наблюдение] E008 rebuild [run 48926007159](https://github.com/Avukatum/NVForever/actions/runs/48926007159) completed/success; source 4597ee869faeea94d4922a53b3b8648ba7278fe1; workflow 3b65ccf448a67906b5f70736f2ec05d7f9cd6570; [архив 16595989586](https://github.com/Avukatum/NVForever/actions/runs/48926007159/artifacts/16595989586), 295665103 bytes; diagnostics 16597050387. Launcher fixture и shader regressions success; shader test 1m29s, build 21m59s, холодный cache miss; post-cache передано 1114476230 bytes (1.11 GB), post step success. Ускорение E009 ещё не измерено. GitHub API подтвердил наличие только main и legacy-opengl (четыре старые ветки удалены владельцем). Hardware E008 pending: не начинать E009 до результатов. Новую тяжёлую сборку только для проверки optional SHA не запускать; фактическое исполнение автоматического разрешения SHA предстоит проверить на очередном нужном run.


## АКТУАЛЬНО — BUILD-OPT-001 / E008 (2026-12-12)

[наблюдение] E008 [run 48922427347](https://github.com/Avukatum/NVForever/actions/runs/48922427347) completed/success, исходники `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`, workflow head `b63c5911f7b50a8752916118b5bb3e99e934fc3a`. Все шаги, включая GL-009 shader regression, прошли. 26m12s wall; shader test 1m40s; build 22m45s; target 7.9G; ELF 1500729048 bytes; rustc 1.100.1. Архив E008 отсутствует (владелец сообщил о случайном удалении; API показывает только diagnostics 16595775494). Аппаратного результата ещё нет.

[код] Инфраструктурная ревизия `4597ee869faeea94d4922a53b3b8648ba7278fe1` на legacy-opengl: только launcher и workflow triggers, без изменений игрового движка. Универсальный workflow main `5fdf63d24cee33c5603bc2ba1d2c1d9eb3986779`. Обе game-data-guard проверки success: runs 48925152687 и 48925269281; тяжёлый upstream CI не запущен. Подробности, правила кэша и восстановление — [BUILD-OPT-001](BUILD-OPT-001.md).

[план] Восстановить E008 новым ручным запуском [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), branch main, experiment=E008, source_sha=4597ee869faeea94d4922a53b3b8648ba7278fe1, use_cache=true, keep_debug_info=true. Это новая инфраструктурная ревизия E008, не E009; manifest должен содержать её фактический SHA. Первый запуск создаёт кэш; проверить run и post-cache, сохранить архив. После получения архивa — аппаратный E008 по TESTING.md. НЕ приступать к E009 до результата аппаратного теста. Старые записи ниже исторические; не требовать старых резервных веток и не редактировать YAML ради смены номера/SHA.


## АКТУАЛЬНО — E008 workflow подготовлен (2026-12-12)

[код] E008 подготовлена, CI и аппаратный тест ещё не выполнены. Контрольная ветка `legacy-e007` проверена на `b25740438f52c1ca6b6050238759dc29286479e5`; рабочая `legacy-opengl` — `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`. Коммиты: GL-009 Naga/HAL `74e372a7423220815cef32d34c0a3a9f2b3c14c4`; shader regressions `98a83ddc1fcd758b606411fe7f70035296515949`; launcher `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`. Workflow main `f0ee6ced99bae3afeb84f6157c793acfc24c32e3` закрепляет точный E008 source. [Ручная сборка](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), main, keep_debug_info=true по умолчанию. Run ID появится после запуска владельцем; автоматический dispatch через подключённый GitHub недоступен.

[код] Статическая проверка launcher: сохранён mode 100755, hash-object совпадает с Git blob 10b8dbbc8a0c5864a87413f23aa7d7f997151bfc; bash -n PASS, два запуска с заглушкой exit 42 PASS (два уникальных colocated logs, stdout/stderr, tee, фактический exit code, профиль и флаги, obsolete log dir не создаётся). Это не тест движка или GPU. Workflow pin/manifest/archive/dispatch/debug switch и fixture проверены структурно, не исполнены. Добавлен opt-in cargo test -p nvf-shader-tests --test legacy_gl_depth --features legacy-gl-depth с GLSL checked/unchecked 2D/array/MSAA, comparison-only, negative mixed/ES/Restrict, SPIR-V и glslangValidator в CI. Локально Rust не компилировался, glslang/shader tests ещё не запускались. Не выдавать их за PASS.

[код] CI добавляет glslang-tools и NVF_LEGACY_GLSLANG=1 для нового shader test, оставляет cargo lock check, обе backend features, license checks, ldd, fixture, raw tar.gz, debug switch. Архив: `nvforever-legacy-e008-linux-x86_64.tar.gz`. Никаких локальных сборок Rust. Сохранить E007 как контрольную версию; при CI failure передать первый шаг/лог, не подменять source pin.

---

**Предыдущие записи ниже — исторические; актуальная информация E008 выше.**

## АКТУАЛЬНО — E007 CI completed/success, аппаратный тест FAIL

[наблюдение] E007 CI [run 48874887139](https://github.com/Avukatum/NVForever/actions/runs/48874887139) completed/success, job 150300849592; все шаги (launcher fixture, GLES/Vulkan feature graphs, build, ldd, licenses/checksum, raw archive) success. Workflow head d58768302c7a7d475817e804300a8b14b3e4a022, source pin b25740438f52c1ca6b6050238759dc29286479e5. Архив [16570237577](https://github.com/Avukatum/NVForever/actions/runs/48874887139/artifacts/16570237577), 295659532 bytes, artifact digest sha256:3164e5a14d92b7caf7c7907c462f96e4828b32fe00c270484dcc54c3c780abe5. Diagnostics 16570137733. Не путать artifact digest с SHA256 внутреннего ELF. Ранее записанный локальный PASS без сохранённого подтверждения не считать установленным; CI fixture подтверждён независимо.

[наблюдение] Launcher на реальной машине сохранил полный уникальный журнал рядом с executable, exit 1 / tee 0. Повторный запуск E007 не требуется. E008 workflow ещё не подготовлен; старый pin не менять до готовности патчей GL-009.

---

**Ниже — исторические записи до аппаратного теста E007; текущий статус указан выше.**

## АКТУАЛЬНО — E007 workflow и упаковка

[код] E007 source [b25740438f52c1ca6b6050238759dc29286479e5](https://github.com/Avukatum/NVForever/tree/b25740438f52c1ca6b6050238759dc29286479e5), ветка `legacy-opengl`. Контрольная `legacy-e006` закреплена на `2b333e128b5a38767c70984f29dbe76c6df21ddc`; E004/E005 не изменены. Main workflow commit `71c41d21ca773b49997e376d092de850a9a9fbbf` закрепляет точный E007 SHA. [Ручная сборка](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) — branch main, keep_debug_info=true по умолчанию. **E007 подготовлена к CI; сборка не запущена, Rust/WESL runtime и GPU ещё не проверены.** E006 CI success, но New Game FAIL; не повторять E006 вслепую.

[код] `tools/release/run-legacy-gl.sh` (mode 100755) в [b25740438f52c1ca6b6050238759dc29286479e5](https://github.com/Avukatum/NVForever/tree/b25740438f52c1ca6b6050238759dc29286479e5): аппаратный GL, Vanilla, Low, windowed 1280x800, русский/CP1251, MSAA 1, upscaling/frame generation off, FPS on, test-home-e007; NVF_REPORTS=0, полный stdout/stderr через tee. Основной журнал всегда рядом с бинарником и launcher: `nvforever-legacy-e007-YYYYMMDD-HHMMSS-XXXXXX.log` (mktemp, уникальный даже в одну секунду). Старый NVF_LEGACY_LOG_DIR игнорируется. Каталог приложения должен быть доступен для записи. Итоговый абсолютный путь и фактический exit code выводятся и сохраняются; ненулевой exit code приложения возвращается launcher, при успехе приложения но ошибке tee возвращается ошибка tee. Внутренние штатные журналы не менялись.

[код] Workflow сохраняет manual dispatch main, Ubuntu 24.04 standard runner, cargo build --release --locked -p nvforever --features wgpu/gles -j 4, проверки feature graphs GLES/Vulkan, Cargo.lock, CLI help, ldd/glibc, license notices (включая glow/khronos-egl), schemas/lang, SHA256, executable mode, диагностику при failure. Упаковка: `nvforever-legacy-e007-linux-x86_64.tar.gz`, actions/upload-artifact archive:false; keep_debug_info=false выполняет strip --strip-debug только копии. Никаких изменений upstream CI/release.

[наблюдение] В изолированном контейнере без Rust/GPU/игры выполнены проверки побайтно идентичных Git blobs: launcher `7794c41f6b21f31ef2c042eb37afffb39802e57e`, workflow `962f678b9e7ca54a746b8c0938a3922efdc062b7`. YAML BaseLoader parse PASS; bash -n launcher и всех run-блоков PASS; реальный shell mock fixture PASS: два запуска в одну секунду из внешнего каталога, game path с пробелом, env/flags/manifest/checksums, уникальные colocated logs, stdout/stderr и exit 42, абсолютные пути; старый NVF_LEGACY_LOG_DIR не изменяет расположение. Это не компиляция Rust, не проверка схемы Actions целиком, не CI и не GPU тест.

Коннектор не поддерживает первый workflow_dispatch; владелец вручную запускает Run workflow на main. После CI сверить manifest/source/workflow SHA, статус шагов и артефакты, записать run ID и checksum в STATUS/EXPERIMENTS/HANDOFF. Для аппаратного теста см. [TESTING.md](TESTING.md#актуальные-самодостаточные-команды-запуска).

---

**Ниже — исторические сведения предыдущих итераций; прежние пометки «актуально» и команды больше не являются текущей инструкцией.**

## АКТУАЛЬНО — E006 workflow и упаковка

[наблюдение] E006 CI [run #5 / 48866232724](https://github.com/Avukatum/NVForever/actions/runs/48866232724) completed/success, workflow e2ea576e47b366730a34bb71d7fb3879f4e0f276, source 2b333e128b5a38767c70984f29dbe76c6df21ddc. GitHub API подтвердил success всех шагов, включая проверку launcher, cargo build GLES+Vulkan, упаковку и загрузку raw tar.gz. [Архив](https://github.com/Avukatum/NVForever/actions/runs/48866232724/artifacts/16568060654) 295700360 bytes, digest sha256:5cf59da886ed0ee59a0ba483b42e03603b11f76858611172f507508bc3646e8c; [diagnostics](https://github.com/Avukatum/NVForever/actions/runs/48866232724/artifacts/16568010763). Владелец начал скачивание. Аппаратный тест E006, визуальная корректность, FPS и Vulkan regression ещё не проверены.

[план] Открыта отложенная задача **GL-006-R (P2, средний приоритет)**: восстановить DOF, motion blur, photo bokeh и размытие фона Pip-Boy с резким передним планом на аппаратном GL. Четыре подзадачи и критерии приёмки — [TECHNICAL.md#gl-006-r--восстановить-полноценную-постобработку-с-глубиной-в-opengl](TECHNICAL.md#gl-006-r--восстановить-полноценную-постобработку-с-глубиной-в-opengl). Вернуться после стабильного Vanilla/3D; не закрывать как решённую по успешному CI или обходу GL-006.

[решение] По просьбе владельца удалена дополнительная диагностика Low: [commit 2b333e128b5a](https://github.com/Avukatum/NVForever/commit/2b333e128b5a38767c70984f29dbe76c6df21ddc). Файл quality.rs восстановлен побайтно до E005 (blob 89f334fdd473ff395993db8aa100fcc3e6825737), в launcher удалён анализ журнала на Low confirmed/NOT confirmed. Причина Very High в E005 — пропущенный в команде флаг, а не установленный дефект пресетов. Штатный --quality low, исходное логирование E005, полный журнал, exit code и остальные исправления сохранены. Workflow закреплён на новом SHA; тест launcher и компиляция успешно выполнены в CI.

[историческая проверка предыдущей ревизии launcher] Локально в изолированном контейнере ассистента, без Rust/игры/GPU: Git blob SHA скопированного launcher совпал с репозиторием (ae769890cacd6d271ebfdc14eecf8c925188f433); bash -n PASS; mock fixture с путём игры с пробелом, env/flags, manifest/checksum, полный stdout/stderr и exit 42 PASS. Это не CI и не реальная проверка Low. В Git mode 100755, workflow pin E006/один archive:false проверены повторным чтением. CI/hardware pending.

[код] E006 source [2b333e128b5a38767c70984f29dbe76c6df21ddc](https://github.com/Avukatum/NVForever/tree/2b333e128b5a38767c70984f29dbe76c6df21ddc) на legacy-opengl; E005 сохранена веткой legacy-e005 на ca6089c7be7cd72b38e49e718ce340f310b88395, E004 сохранена. Workflow main закрепляет E006, [manual dispatch](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), keep_debug_info=true по умолчанию. **E006 CI completed/success; hardware validation pending.** Коннектор не предоставляет workflow_dispatch; владелец запускает Run workflow на main. Не повторять E005 или старый Vulkan baseline без новой причины.

[код] Workflow сохраняет --locked, feature graphs GLES+Vulkan, glibc/ldd/лицензии/schemas/lang, strip-debug только копии. Артефакт один raw tar.gz с archive:false; диагностика отдельным стандартным артефактом. В архив добавлен executable run-legacy-gl.sh; sha256sum обоих файлов, tar listing/mode, CLI help checks, bash -n, mock fixture проверяет скрипт без GPU/game data. CI fixture и компиляция успешно пройдены; изолированный mock test вне CI пройден для предыдущей ревизии launcher; после удаления диагностики Low тест CI успешно пройден. Не выдавать имитацию за аппаратный тест.

### Первый аппаратный E006 после CI success

Отдельно распаковать `nvforever-legacy-e006-linux-x86_64.tar.gz`, не смешивать с E005. Из каталога E006:

```bash
./run-legacy-gl.sh
```

Если каталог FalloutNV не соседний: `./run-legacy-gl.sh "/путь/к/FalloutNV"` (принимает корень установки или Data). Исполняемый скрипт проверяет manifest E006, SHA256 бинарника и самого скрипта, схемы и ru.toml; создаёт отдельный test-home-e006; принудительно запрашивает GL и hardware guard (IntegratedGpu/DiscreteGpu), functionality, CP1251 и opt-in ru после apply_stored. 1280x800 windowed, --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps. Отчёты отключены. Полные stdout+stderr через tee в уникальный файл в ~/nvforever-legacy-logs (NVF_LEGACY_LOG_DIR при необходимости), сохранён exit status; в конце путь к журналу и exit code. Не копировать длинный терминальный вывод в чат, приложить файл. Сырые журналы не публиковать. Проверить adapter Intel/Gl, EGL и фактические stage limits (ожидаемые 32, не гарантированы), GL-003..006, штатную строку `startup request Low, actual Low` при необходимости, язык ru и реальные глифы, 1280x800/FPS, New Game/intro/3D. При первом вылете не повторять тот же тест без анализа; при успехе штатно выйти, повторить с тем же профилем, проверить воду, тени, прозрачность, сохранение/загрузку и FPS в мире. Не считать успех CI доказательством совместимости GPU.

Старые команды ниже исторические.


## АКТУАЛЬНО — E006 подготовка после E005 hardware FAIL

[наблюдение] 2026-12-11, E005 hardware: Ubuntu 26.10, kernel 7.3.0-9-generic, i7-4770HQ, 15.5 GiB RAM, Intel Iris Pro P5200 (Haswell GT3), Mesa 26.2.4-1ubuntu1, аппаратный Gl 4.6 Core, IntegratedGpu, windowed 1280x800 physical/logical, Fifo. E005 source ca6089c7be7cd72b38e49e718ce340f310b88395; CI [run 48851521706](https://github.com/Avukatum/NVForever/actions/runs/48851521706) completed/success, workflow SHA aafb9b8b79c4afea8272e6bcc6712319f5fb1d2d. CI проверен API; manifest скачанного экземпляра отдельно не получен. Локальный журнал владельца nvforever-e005-crash.log (1362 строки), очищенные выдержки ниже; сырой журнал не публикуется.

[план] Перед E006 CI проверить все существующие scripts/launcher wrappers и сборочный workflow. Добавить в raw tar.gz проверенный исполняемый Bash launcher (например run-legacy-gl.sh) с определением каталога по своему пути, отдельным тестовым профилем, configurable game dir (default соседний FalloutNV), явными --window windowed --size 1280x800 --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps; NVF_REPORTS=0 WGPU_BACKEND=gl NVF_CODE_PAGE=1251 NVF_LANG_DIR и NVF_PLAY_SCRIPT_FUNCTIONS; полный stdout/stderr в уникальный timestamped .log в доступной домашней папке, одновременно в консоль (tee), set -o pipefail / сохранение exit status процесса, напечатать путь к логу и exit code; не терять stderr, не перезаписывать журнал, не требовать копировать длинный терминальный текст в чат. Проверять paths/checksum, включить скрипт в SHA256SUMS.txt и проверить bash -n, tar listing и executable bit в CI. Не изменять официальные Vulkan launcher/scripts без необходимости; если есть общий скрипт, сохранить его обычный путь. Отдельный Vulkan режим при необходимости с явным backend. Обновить TESTING.md, BUILD.md и HANDOFF.md с командой именно нового скрипта. Опциональный strip-debug, --locked, GLES+Vulkan, lang/schemas/licenses, один raw tar.gz, diagnostics сохранить.

E006 ещё не создан и не запущен. Сохранить E005 как legacy-e005, E004 и run artifacts не менять. Обновить workflow pin после финального source SHA, manifest, E006 names, smoke --help и синтаксис launcher. Старые команды/версии ниже — история.

> Актуально E005: source `ca6089c7be7cd72b38e49e718ce340f310b88395`; workflow checkout точного SHA (не плавающей ветки), manual dispatch [здесь](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) на main. Raw nvforever-legacy-e005-linux-x86_64.tar.gz, legacy-e005-diagnostics, manifest E005; CLI --help smoke. Сохранены backend graph checks, --locked, лицензии, schemas/lang и strip option. keep_debug_info=true по умолчанию для текущей диагностики; false — trim debug копии, размеры фиксируются. E004 сохранён веткой legacy-e004 и историческим workflow; CI E005 ещё не запущен, локально не компилируем.


> Актуальный переход E004 → E005: E004 [run 48842424956](https://github.com/Avukatum/NVForever/actions/runs/48842424956) success; source ca83e9e7857460abae63100ce49e00910ece94b8. Raw tar.gz и lang уже получены владельцем. E005 ещё не реализован; только после обратимых патчей (TECHNICAL.md) закрепить новый source SHA, обновить имена E005, сохранить ручной workflow, --locked, GLES+Vulkan, schemas/lang и диагностику. Фактический strip/ELF size E004 не проверены. E004 не пересобирать.

## Решение

Локальные исходники, Cargo cache и target не нужны. Владелец скачивает только артефакт. Оценка 40–50 ГБ ранее была запасом на весь локальный процесс, а не размером репозитория. Хранение fork-объектов и свободное место CI — разные ресурсы.

Стандартные runner для публичных репозиториев обычно бесплатны; актуальные лимиты см. [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) и [billing](https://docs.github.com/en/billing/managing-billing-for-your-products/managing-billing-for-github-actions/about-billing-for-github-actions). Не использовать платные runner, self-hosted или внешние сервисы без разрешения. Место на runner измерять, а не выводить из заявленных 14 GB SSD. Успех upstream CI — ориентир, не гарантия.

## Подтверждённая конфигурация upstream

[release.yml v0.9.1](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/.github/workflows/release.yml): ubuntu-24.04, Rust stable, системные зависимости libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev; pinned actions. Корень и engine — отдельные Cargo workspace. Upstream собирает:
```bash
cargo build --release --locked -p fnvtool -p nvf-launcher
(cd engine && cargo build --release --locked -p nvforever -p nvf-viewer)
```
Для первой проверки собираем только nvforever. ubuntu-24.04 предпочтительна для совместимости glibc (2.39); целевая архитектура x86_64-unknown-linux-gnu. Версию rustc/cargo фиксировать в manifest; не утверждать неподтверждённый MSRV. Смотри [development.md](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/docs/development.md).

## Реализация E003 (сборка успешна)

[Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) зарегистрирован как active (ID 450016030). Исходный commit workflow: `9d88247e176d6a1c3c19b9483f17ad3ba58d388c`. Для запуска выбрать main и нажать Run workflow. Ввод произвольного ref намеренно исключён: checkout legacy-opengl обязан совпасть с SHA базы E003. При следующем эксперименте менять ожидаемый SHA осознанно. Таймаут 90 минут; 4 jobs Cargo; cache не используется. Actions закреплены на SHA. Артефакты первого run: `legacy-e003-diagnostics` (включая ошибки) и `legacy-e003-linux-x86_64` (ZIP с tar.gz), 7 дней. Следующие run используют прямую загрузку tar.gz, см. ниже. Проверяются оба backend feature, неизменность lockfile, ldd и glibc <= 2.39. Генератор лицензий upstream используется с metadata GLES; исходники и workflow доступны по точным SHA в manifest. Не задаётся NVF_OFFICIAL_BUILD; NVF_REPORTS=0. Стандартные upstream workflows не редактировались. Первый запуск успешно завершён; см. STATUS.md и EXPERIMENTS.md.

### Формат бинарных артефактов (обязательное правило)

По требованию владельца следующие бинарные артефакты скачиваются напрямую как один стандартный Linux .tar.gz (actions/upload-artifact v7, `archive: false`, один файл; имя артефакта равно имени файла). Сохраняются executable bit, лицензии, manifest, внутренний SHA256SUMS.txt для бинарника. SHA256 tar.gz публикуется в логе и отдельной диагностике. Формат диагностики не меняется. Старый E003 ZIP неизменен; новый формат проверен по action.yml/README закреплённой версии, но ещё не испытан в новом run. Повторную компиляцию ради упаковки не запускать.

Документация закреплённой версии: [action.yml](https://github.com/actions/upload-artifact/blob/cf430e030ddbb5b0abf93d22962f4752f3646cd9/action.yml), [README](https://github.com/actions/upload-artifact/blob/cf430e030ddbb5b0abf93d22962f4752f3646cd9/README.md).

```yaml
path: legacy-dist/nvforever-legacy-e003-linux-x86_64.tar.gz
archive: false
```

Скачанный tar.gz распаковать один раз: `tar -xzf nvforever-legacy-e003-linux-x86_64.tar.gz`. Проверить внутренний SHA256SUMS.txt в каталоге распаковки командой `sha256sum -c SHA256SUMS.txt`.

### Размер бинарника (упаковка, не изменение оптимизации)

Владелец сообщил: распакованный E003 nvforever-gl занимает около 1.5 ГБ (точный размер и секции ещё не измерены на его машине). Проверено: upstream engine/Cargo.toml v0.9.1 задаёт release debug = "line-tables-only"; CI E003 сообщает with debug_info, not stripped. Основная гипотеза — отладочные секции и обычные символы, а не только GLES; вклад секций и точное сравнение с официальным Linux ELF ещё не измерены. В следующих сборках сохраняем исходный release profile и применяем GNU strip --strip-debug только к копии для распространения. Обычная таблица символов остаётся для имён функций; исходные строки могут отсутствовать в backtrace. Для специальных диагностических сборок manual input keep_debug_info=true пропускает strip (по умолчанию false). CI записывает размер в байтах до/после, readelf -SW обоих вариантов, повторно проверяет ldd упакованного файла, затем вычисляет SHA256. Реальный выигрыш ещё не измерен. Не запускать повторную сборку только ради размера: текущий E003 годится для первого аппаратного теста. При желании локально сделать копию и strip --strip-debug, не трогая исходный бинарник; проверить исходную контрольную сумму до изменения.

### Уменьшение уже скачанного E003 без перекомпиляции

Владелец уже распаковал E003, но strip не делал. Сначала использовать неизменённый файл для T1–T3; затем при необходимости из каталога, где лежит nvforever-gl, выполнить в Bash:

```bash
# Если доступен исходный SHA256SUMS.txt из архива:
# sha256sum -c SHA256SUMS.txt
df -h .
stat -c '%n %s bytes' nvforever-gl
command -v strip
# Если strip отсутствует: sudo apt install binutils
# Создаём отдельную копию; исходный ELF не меняем.
# Сначала убедиться, что имя nvforever-gl-small свободно.
strip --strip-debug -o nvforever-gl-small nvforever-gl
chmod +x nvforever-gl-small
stat -c '%n %s bytes' nvforever-gl nvforever-gl-small
file nvforever-gl-small
sha256sum nvforever-gl nvforever-gl-small
ldd nvforever-gl-small
```

Проверить свободное место перед операцией; выходной файл имеет новый SHA256. Не сравнивать его со старым checksum. Для проверки эквивалентности запустить теми же параметрами, изменив только имя бинарника. Если нужно диагностировать номера строк, снова использовать исходный nvforever-gl. Не удалять оригинал до завершения диагностики. Никаких обещаний конкретного размера до измерения. В следующих облачных сборках измерять эффект strip, не менять оптимизацию или backend ради размера без отдельного эксперимента.

### План и требования для следующих итераций

- Файл .github/workflows/legacy-build.yml на default branch; только workflow_dispatch, без push/tag/release триггера. В E003 фиксированный ref экспериментальной ветки legacy-opengl и строгая проверка исходного SHA. Checkout именно этого ref с записью git rev-parse HEAD; не собирать main по умолчанию. Не исполнять чужие произвольные PR. Минимальные permissions: contents: read; без секретов, release upload или публикации пакетов. Зафиксировать проверенные SHA используемых Actions; ориентироваться на upstream.
- ubuntu-24.04, таймаут, concurrency (не плодить одновременные сборки), Rust stable; вывод rustc -Vv, cargo -V, uname -m, free -h, df -h. Системные зависимости из release.yml; EGL/GL dev-пакеты добавить только если требуются. build-essential/pkg-config при необходимости. Проверить место до/после checkout, установки пакетов, resolution и сборки. Не включать огромный cache первой попытки.
- В engine сначала проверить стандартный и экспериментальный feature graph. Затем сборка release; никаких target-cpu=native, изменений release profile или удаления Vulkan.
```bash
set -euo pipefail
cd engine
cargo tree --locked -p nvforever -e features -i wgpu
cargo tree --locked -p nvforever --features wgpu/gles -e features -i wgpu
cargo tree --locked -p nvforever --features wgpu/gles -e features -i wgpu-hal
cargo build --release --locked -p nvforever --features wgpu/gles -j 4 2>&1 | tee build-gl.log
```
Если несколько версий, уточнить package ID; если lockfile требует изменения, изучить минимальный diff без --locked в отдельном эксперименте, зафиксировать проверенный Cargo.lock, затем повторить --locked. Не выполнять cargo update без причины. Если feature не активна, рассмотреть явное добавление gles в engine/nvforever/Cargo.toml, не удаляя vulkan.
- Проверить результат: file, ldd, objdump -T (GLIBC_*), sha256sum. Ожидается engine/target/release/nvforever. Подготовить tar.gz с сохранением executable bit; SHA256, manifest (upstream base, actual SHA, rustc/cargo, features, command, runner OS), feature tree и очищенный build log. Загружать сам tar.gz отдельным Actions artifact с archive: false (разумная retention, например 7 дней); на ошибке сохранять диагностические логи, но не весь target. Не включать секреты или игровые данные.
- При ENOSPC: измерить du -sh для target, cargo cache, checkout; удалить только ненужные предустановленные toolchain при подтверждённой необходимости, не трогать зависимости сборки; рассмотреть снижение jobs при OOM. Не путать нехватку диска и RAM. Не обещать успешную сборку до её результата.

## Установка и откат

Скачивание: Actions → конкретный run → Artifacts, сверить SHA256 и commit. В копии официального Linux-релиза **той же версии 0.9.1** положить бинарник рядом с оригинальным, не заменяя его без резервной копии. Сохранить структуру launcher, schemas, lang, scripts, ресурсы. Проверить, как официальный скрипт задаёт cwd, аргументы и окружение; при необходимости создать локальную копию скрипта с изменённым именем исполняемого файла. Убедиться, что автообновление не перезаписывает эксперимент. Не устанавливать в оригинальную папку FalloutNV и не перезаписывать сохранения.

```bash
chmod +x ./nvforever-gl
file ./nvforever-gl
ldd ./nvforever-gl | grep 'not found'
```
Отсутствие вывода grep не подтверждает наличие всех динамически загружаемых библиотек. Для отката — запустить оригинальный nvforever с исходной конфигурацией. Смотри TESTING.md.

## Управление через GitHub

Владелец может включить Actions в форке через вкладку Actions, если GitHub просит разрешение. Ручной Run workflow доступен после размещения workflow на default branch. Подключённый GitHub API умеет читать логи и артефакты; запись workflow подтверждена; операции первого dispatch в текущем connector нет (первый запуск E003 выполнен владельцем через браузер). Не менять оригинальные release.yml, ci.yml, android.yml, game-data-guard.yml. Не создавать тег/релиз на этапе эксперимента.
