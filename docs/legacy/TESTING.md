# Нативные тесты и критерии приёмки

## АКТУАЛЬНО — упрощённый запуск Legacy (2026-12-12)

[код] Номер experiment обязателен, source_sha необязателен. Для новой версии на [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) выбрать main, ввести только E009/E010/...; source_sha оставить пустым, use_cache и keep_debug_info оставить true. Workflow в начале job один раз получает точный SHA HEAD ветки legacy-opengl через GitHub API, проверяет 40 hex, передаёт его в checkout, сверяет фактический HEAD и записывает SHA и source_selection в manifest/log. При явном SHA используется именно он; ошибка разрешения/валидации останавливает сборку. Не подменять отсутствующий или неверный явный SHA новым. Cache key не изменён.

[правило для нового чата] При обычном новом эксперименте не требовать ввод SHA вручную; перед запуском проверить, что нужные изменения находятся в HEAD legacy-opengl и указать номер эксперимента. Для восстановления старой сборки обязательно найти фактический source_sha в manifest/EXPERIMENTS/STATUS/истории конкретного Actions run и дать владельцу точный 40-символьный SHA для ручного ввода. Не угадывать по текущему HEAD. Для точного повторения использовать также соответствующие параметры и при необходимости исторический workflow; E004–E007 и первоначальная E008 имеют прежние launcher/workflow. Re-run jobs с пустым source_sha может повторно разрешить уже другой HEAD: для воспроизводимости запускать новый dispatch с явным старым SHA. Если исходники изменены для исправления, это новая ревизия, а не воспроизведение старой.

[наблюдение] E008 rebuild [run 48926007159](https://github.com/Avukatum/NVForever/actions/runs/48926007159) completed/success; source 4597ee869faeea94d4922a53b3b8648ba7278fe1; workflow 3b65ccf448a67906b5f70736f2ec05d7f9cd6570; [архив 16595989586](https://github.com/Avukatum/NVForever/actions/runs/48926007159/artifacts/16595989586), 295665103 bytes; diagnostics 16597050387. Launcher fixture и shader regressions success; shader test 1m29s, build 21m59s, холодный cache miss; post-cache передано 1114476230 bytes (1.11 GB), post step success. Ускорение E009 ещё не измерено. GitHub API подтвердил наличие только main и legacy-opengl (четыре старые ветки удалены владельцем). Hardware E008 pending: не начинать E009 до результатов. Новую тяжёлую сборку только для проверки optional SHA не запускать; фактическое исполнение автоматического разрешения SHA предстоит проверить на очередном нужном run.


## АКТУАЛЬНО — BUILD-OPT-001 / E008 (2026-12-12)

[наблюдение] E008 [run 48922427347](https://github.com/Avukatum/NVForever/actions/runs/48922427347) completed/success, исходники `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`, workflow head `b63c5911f7b50a8752916118b5bb3e99e934fc3a`. Все шаги, включая GL-009 shader regression, прошли. 26m12s wall; shader test 1m40s; build 22m45s; target 7.9G; ELF 1500729048 bytes; rustc 1.100.1. Архив E008 отсутствует (владелец сообщил о случайном удалении; API показывает только diagnostics 16595775494). Аппаратного результата ещё нет.

[код] Инфраструктурная ревизия `4597ee869faeea94d4922a53b3b8648ba7278fe1` на legacy-opengl: только launcher и workflow triggers, без изменений игрового движка. Универсальный workflow main `5fdf63d24cee33c5603bc2ba1d2c1d9eb3986779`. Обе game-data-guard проверки success: runs 48925152687 и 48925269281; тяжёлый upstream CI не запущен. Подробности, правила кэша и восстановление — [BUILD-OPT-001](BUILD-OPT-001.md).

[план] Восстановить E008 новым ручным запуском [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), branch main, experiment=E008, source_sha=4597ee869faeea94d4922a53b3b8648ba7278fe1, use_cache=true, keep_debug_info=true. Это новая инфраструктурная ревизия E008, не E009; manifest должен содержать её фактический SHA. Первый запуск создаёт кэш; проверить run и post-cache, сохранить архив. После получения архива сверить `grep -Fx 'source_sha=4597ee869faeea94d4922a53b3b8648ba7278fe1' manifest.txt`, затем `sha256sum -c SHA256SUMS.txt` и `./run-legacy-gl.sh` из отдельного каталога. Остальные критерии E008 ниже; старый SHA относится только к исходному архиву. НЕ приступать к E009 до результата аппаратного теста. Старые записи ниже исторические; не требовать старых резервных веток и не редактировать YAML ради смены номера/SHA.


## АКТУАЛЬНО — E008 проверка GL-009 (2026-12-12)

[код] E008 подготовлена, CI и аппаратный тест ещё не выполнены. Контрольная ветка `legacy-e007` проверена на `b25740438f52c1ca6b6050238759dc29286479e5`; рабочая `legacy-opengl` — `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`. Коммиты: GL-009 Naga/HAL `74e372a7423220815cef32d34c0a3a9f2b3c14c4`; shader regressions `98a83ddc1fcd758b606411fe7f70035296515949`; launcher `9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d`. Workflow main `f0ee6ced99bae3afeb84f6157c793acfc24c32e3` закрепляет точный E008 source. [Ручная сборка](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), main, keep_debug_info=true по умолчанию. Run ID появится после запуска владельцем; автоматический dispatch через подключённый GitHub недоступен.

[код] Статическая проверка launcher: сохранён mode 100755, hash-object совпадает с Git blob 10b8dbbc8a0c5864a87413f23aa7d7f997151bfc; bash -n PASS, два запуска с заглушкой exit 42 PASS (два уникальных colocated logs, stdout/stderr, tee, фактический exit code, профиль и флаги, obsolete log dir не создаётся). Это не тест движка или GPU. Workflow pin/manifest/archive/dispatch/debug switch и fixture проверены структурно, не исполнены. Добавлен opt-in cargo test -p nvf-shader-tests --test legacy_gl_depth --features legacy-gl-depth с GLSL checked/unchecked 2D/array/MSAA, comparison-only, negative mixed/ES/Restrict, SPIR-V и glslangValidator в CI. Локально Rust не компилировался, glslang/shader tests ещё не запускались. Не выдавать их за PASS.

[план] После CI success скачать только nvforever-legacy-e008-linux-x86_64.tar.gz (raw, без ZIP); распаковать отдельно от E007, перейти в каталог с executable/manifest. Проверить SHA256 и pin, затем:
```bash
grep -Fx 'source_sha=9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d' manifest.txt
sha256sum -c SHA256SUMS.txt
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Если игра в другом месте — передать путь явно. Launcher сам проверяет manifest/checksums; отдельный test-home-e008, Low, 1280×800 windowed, hardware GL, ru/CP1251, MSAA 1, FPS; полный уникальный log рядом с executable. Не удалять E007. Наблюдать меню → New Game → вступление → 3D мир; при успехе проверить движение, камеру, прозрачность, дым/частицы, освещение/тени, позже воду (SSR, refract, intersections) без принудительного повышения качества. При вылете приложить полный log, точный exit, первую fatal error и стадию; при успехе также log и FPS. GL-009 PASS только после реального shader/pipeline creation и прохода прежней точки сбоя; визуальные эффекты отдельно. Vulkan runtime не повторять без согласования владельца.

---

**Предыдущие записи ниже — исторические; актуальная информация E008 выше.**

## АКТУАЛЬНО — E007 тест завершён, следующий E008

[наблюдение] 2026-12-12 E007 hardware New Game FAIL, журнал владельца nvforever-legacy-e007-20261212-050959-WcMSfN.log (полный stdout/stderr; сырой журнал не публиковать). L1–8: E007 manifest/checksums OK, log рядом с executable, ru/CP1251, Low, 1280x800. L302–307: Intel Iris Pro P5200 IntegratedGpu / GL 4.6 Mesa 26.2.4, fragment/vertex 32, combined 160; GL-004 PASS для лимитов. L466–472 actual Low, ru; L562–563 1280x800; L597–598 GL-003/006 fallback; L661–663 GL-002 skip R32Float. GL-001 standard Bevy SSAO guard сохранён L383. Во всём журнале отсутствуют Conflicting samplers / multiple samplers и heuristics assumed D2/D2Array/CubeArray. GL-007/008/005 diagnostic PASS для этого запуска, визуальная корректность теней и массивов, Enhanced и Vulkan runtime всё ещё pending. Три сгенерированных фрагментных GLSL содержат sampler2DArrayShadow / samplerCubeArrayShadow (L6069–6073, 9239–9243, 11909–11913), это подтверждает выход за предыдущий sampler conflict, не доказывает правильное изображение. L5257–5263 New Game 02:10:20.018 UTC, 3D view on 02:10:20.028, intro starts 02:10:20.032. L14425–14451 первая фатальная ошибка 02:10:22.795: WGSL textureLoad from depth textures is not supported in GLSL, pbr_alpha_blend_mesh_pipeline; invalid pipeline in transparent pass, Queue::submit, штатный аварийный shutdown. Exit 1, tee 0 (конец файла). Не свидетельствует о сбое BIK decoder. FPS игрового мира не измерен. Пользователь видел около 1–2 секунд видео. Не повторять E007 без новой гипотезы.

[план] Следующий чат: прочитать AGENTS.md, CLAUDE.md, STATUS/TECHNICAL/EXPERIMENTS/HANDOFF/BUILD/TESTING/UPSTREAM_ISSUES. Создать E007 control branch до правок, исследовать GL-009 и смежные consumers raw depth, вносить обратимые коммиты в legacy-opengl. E008 launcher сохранить все параметры E007, новый профиль, уникальный log рядом с бинарником. Workflow pin точного source E008 только после патчей, manual CI, raw tar.gz; локальный Rust не компилировать. Первый тест E008: menu → New Game → intro → видимая 3D, отсутствие GL-009 и регрессий GL-001–008; проверить прозрачность/частицы/воду, затем сохранения и FPS. Не повторять E007 и не отключать функции вслепую.

---

**Ниже — исторические записи до аппаратного теста E007; текущий статус указан выше.**

## АКТУАЛЬНО — E007: тест после CI

[код] E007 source [b25740438f52c1ca6b6050238759dc29286479e5](https://github.com/Avukatum/NVForever/tree/b25740438f52c1ca6b6050238759dc29286479e5), ветка `legacy-opengl`. Контрольная `legacy-e006` закреплена на `2b333e128b5a38767c70984f29dbe76c6df21ddc`; E004/E005 не изменены. Main workflow commit `71c41d21ca773b49997e376d092de850a9a9fbbf` закрепляет точный E007 SHA. [Ручная сборка](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) — branch main, keep_debug_info=true по умолчанию. **E007 подготовлена к CI; сборка не запущена, Rust/WESL runtime и GPU ещё не проверены.** E006 CI success, но New Game FAIL; не повторять E006 вслепую.

## Актуальные самодостаточные команды запуска

**Только после E007 CI completed/success.** Скачать и отдельно распаковать `nvforever-legacy-e007-linux-x86_64.tar.gz` в доступный для записи каталог, не смешивать с E006. Проверить source_sha в manifest и контрольные суммы. Из каталога E007:

```bash
./run-legacy-gl.sh
```

Если FalloutNV не соседний: `./run-legacy-gl.sh "/путь/к/FalloutNV"` (корень игры или Data). Можно запускать launcher и из другого каталога. Не добавлять собственных настроек для первого теста.

[код] `tools/release/run-legacy-gl.sh` (mode 100755) в [b25740438f52c1ca6b6050238759dc29286479e5](https://github.com/Avukatum/NVForever/tree/b25740438f52c1ca6b6050238759dc29286479e5): аппаратный GL, Vanilla, Low, windowed 1280x800, русский/CP1251, MSAA 1, upscaling/frame generation off, FPS on, test-home-e007; NVF_REPORTS=0, полный stdout/stderr через tee. Основной журнал всегда рядом с бинарником и launcher: `nvforever-legacy-e007-YYYYMMDD-HHMMSS-XXXXXX.log` (mktemp, уникальный даже в одну секунду). Старый NVF_LEGACY_LOG_DIR игнорируется. Каталог приложения должен быть доступен для записи. Итоговый абсолютный путь и фактический exit code выводятся и сохраняются; ненулевой exit code приложения возвращается launcher, при успехе приложения но ошибке tee возвращается ошибка tee. Внутренние штатные журналы не менялись.

Критерии первого hardware test (Ubuntu/Wayland, Intel Iris Pro P5200):
1. GL IntegratedGpu, EGL/Wayland, не llvmpipe/Vulkan, 1280x800, FPS, штатный Low и русский; прежние GL-001–006 не регрессировали.
2. New Game, intro, реальная первая 3D-сцена и управление. GL-007: нет `Conflicting samplers`, `A image was used with multiple samplers`, ошибок pbr_opaque_mesh_pipeline или последующих shader errors. GL-008: нет сообщений D2 vs D2Array, а также Cube/CubeArray. Отсутствие crash в меню не считается успехом.
3. При успехе проверить обычные тени от солнца/spot/point, ALCS near/far при появлении, прозрачность, воду, FPS, сохранение/загрузку, штатный выход и повторный запуск с тем же E007 профилем. Сравнить Vanilla и Enhanced только отдельным тестом после устойчивой Vanilla; Vulkan — отдельный регрессионный тест при необходимости/возможности, не повторять отменённый FPS baseline.
4. При вылете приложить созданный файл из каталога приложения, не копировать длинный терминальный вывод и не публиковать raw log в GitHub; указать этап, exit code и визуальное поведение. Не повторять тот же тест без анализа.
5. Русская локализация/кириллица и ненативное fullscreen остаются обязательными, не закрывать по логу ru. GL-006-R1–R4 и GL-007-R остаются P2.

---

**Ниже — исторические сведения предыдущих итераций; прежние пометки «актуально» и команды больше не являются текущей инструкцией.**

## АКТУАЛЬНО — E006 аппаратный тест только после CI

[наблюдение] E006 CI [run #5 / 48866232724](https://github.com/Avukatum/NVForever/actions/runs/48866232724) completed/success, workflow e2ea576e47b366730a34bb71d7fb3879f4e0f276, source 2b333e128b5a38767c70984f29dbe76c6df21ddc. GitHub API подтвердил success всех шагов, включая проверку launcher, cargo build GLES+Vulkan, упаковку и загрузку raw tar.gz. [Архив](https://github.com/Avukatum/NVForever/actions/runs/48866232724/artifacts/16568060654) 295700360 bytes, digest sha256:5cf59da886ed0ee59a0ba483b42e03603b11f76858611172f507508bc3646e8c; [diagnostics](https://github.com/Avukatum/NVForever/actions/runs/48866232724/artifacts/16568010763). Владелец начал скачивание. Аппаратный тест E006, визуальная корректность, FPS и Vulkan regression ещё не проверены.

[план] Открыта отложенная задача **GL-006-R (P2, средний приоритет)**: восстановить DOF, motion blur, photo bokeh и размытие фона Pip-Boy с резким передним планом на аппаратном GL. Четыре подзадачи и критерии приёмки — [TECHNICAL.md#gl-006-r--восстановить-полноценную-постобработку-с-глубиной-в-opengl](TECHNICAL.md#gl-006-r--восстановить-полноценную-постобработку-с-глубиной-в-opengl). Вернуться после стабильного Vanilla/3D; не закрывать как решённую по успешному CI или обходу GL-006.

[решение] По просьбе владельца удалена дополнительная диагностика Low: [commit 2b333e128b5a](https://github.com/Avukatum/NVForever/commit/2b333e128b5a38767c70984f29dbe76c6df21ddc). Файл quality.rs восстановлен побайтно до E005 (blob 89f334fdd473ff395993db8aa100fcc3e6825737), в launcher удалён анализ журнала на Low confirmed/NOT confirmed. Причина Very High в E005 — пропущенный в команде флаг, а не установленный дефект пресетов. Штатный --quality low, исходное логирование E005, полный журнал, exit code и остальные исправления сохранены. Workflow закреплён на новом SHA; тест launcher и компиляция успешно выполнены в CI.

[код] E006 source [2b333e128b5a38767c70984f29dbe76c6df21ddc](https://github.com/Avukatum/NVForever/tree/2b333e128b5a38767c70984f29dbe76c6df21ddc) на legacy-opengl; E005 сохранена веткой legacy-e005 на ca6089c7be7cd72b38e49e718ce340f310b88395, E004 сохранена. Workflow main закрепляет E006, [manual dispatch](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), keep_debug_info=true по умолчанию. **E006 CI completed/success; hardware validation pending.** Коннектор не предоставляет workflow_dispatch; владелец запускает Run workflow на main. Не повторять E005 или старый Vulkan baseline без новой причины.

### Первый аппаратный E006 после CI success

Отдельно распаковать `nvforever-legacy-e006-linux-x86_64.tar.gz`, не смешивать с E005. Из каталога E006:

```bash
./run-legacy-gl.sh
```

Если каталог FalloutNV не соседний: `./run-legacy-gl.sh "/путь/к/FalloutNV"` (принимает корень установки или Data). Исполняемый скрипт проверяет manifest E006, SHA256 бинарника и самого скрипта, схемы и ru.toml; создаёт отдельный test-home-e006; принудительно запрашивает GL и hardware guard (IntegratedGpu/DiscreteGpu), functionality, CP1251 и opt-in ru после apply_stored. 1280x800 windowed, --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps. Отчёты отключены. Полные stdout+stderr через tee в уникальный файл в ~/nvforever-legacy-logs (NVF_LEGACY_LOG_DIR при необходимости), сохранён exit status; в конце путь к журналу и exit code. Не копировать длинный терминальный вывод в чат, приложить файл. Сырые журналы не публиковать. Проверить adapter Intel/Gl, EGL и фактические stage limits (ожидаемые 32, не гарантированы), GL-003..006, штатную строку `startup request Low, actual Low` при необходимости, язык ru и реальные глифы, 1280x800/FPS, New Game/intro/3D. При первом вылете не повторять тот же тест без анализа; при успехе штатно выйти, повторить с тем же профилем, проверить воду, тени, прозрачность, сохранение/загрузку и FPS в мире. Не считать успех CI доказательством совместимости GPU.

Старые команды ниже исторические. Не запускать E005 вместо E006.


## АКТУАЛЬНО — E005 завершён; следующий тест E006 только после CI

E005 hardware FAIL на New Game/3D, меню работает. См. EXPERIMENTS.md и TECHNICAL.md. Последняя фактическая команда диагностики пропустила --quality low, лог Very High; каноническая E005 команда ниже содержала этот флаг, но не была использована в неизменном виде. Не повторять E005. Не требовать копирования длинного вывода в чат.

[план] Перед E006 CI проверить все существующие scripts/launcher wrappers и сборочный workflow. Добавить в raw tar.gz проверенный исполняемый Bash launcher (например run-legacy-gl.sh) с определением каталога по своему пути, отдельным тестовым профилем, configurable game dir (default соседний FalloutNV), явными --window windowed --size 1280x800 --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps; NVF_REPORTS=0 WGPU_BACKEND=gl NVF_CODE_PAGE=1251 NVF_LANG_DIR и NVF_PLAY_SCRIPT_FUNCTIONS; полный stdout/stderr в уникальный timestamped .log в доступной домашней папке, одновременно в консоль (tee), set -o pipefail / сохранение exit status процесса, напечатать путь к логу и exit code; не терять stderr, не перезаписывать журнал, не требовать копировать длинный терминальный текст в чат. Проверять paths/checksum, включить скрипт в SHA256SUMS.txt и проверить bash -n, tar listing и executable bit в CI. Не изменять официальные Vulkan launcher/scripts без необходимости; если есть общий скрипт, сохранить его обычный путь. Отдельный Vulkan режим при необходимости с явным backend. Обновить TESTING.md, BUILD.md и HANDOFF.md с командой именно нового скрипта. Опциональный strip-debug, --locked, GLES+Vulkan, lang/schemas/licenses, один raw tar.gz, diagnostics сохранить.

Критерии E006: manifest source SHA/experiment E006, hardware Intel IntegratedGpu/Gl, 1280x800 Fifo, GL-001/002, отсутствие GL-003..006 validation errors, Low и mapped rows (или объяснённый Custom от явных overrides), первый кадр/меню, штатный выход, повтор с тем же профилем, New Game, intro, реальная 3D-сцена. При вылете приложить .log, не повторять вслепую. Проверить визуально русский и позже FPS в мире/воду/сохранение; fullscreen scaling отдельно. До подготовки E006 новые команды не объявлять готовыми; ниже исторические команды.

## Актуальная команда E005 — только после успешного CI

Отдельно распаковать E005, не заменять E004. В Bash из каталога сборки (FalloutNV в соседнем каталоге; при иной структуре заменить --data), проверить manifest source SHA `ca6089c7be7cd72b38e49e718ce340f310b88395`, `ldd ./nvforever-gl` и checksum; если checksum не совпал, НЕ запускать. Команда с явным настоящим Low (набор preset files должен быть в корне установки), CP1251/lang, отдельным профилем; повторить ту же команду после штатного закрытия, логи получают разные timestamps. Если ошибка при Low, сначала анализировать лог; не менять настройки вслепую.

```bash
set -o pipefail
sha256sum -c SHA256SUMS.txt && \
NVF_REPORTS=0 WGPU_BACKEND=gl NVF_CODE_PAGE=1251 NVF_LANG_DIR="$PWD/lang" \
NVFOREVER_HOME="$PWD/test-home-e005" NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
RUST_BACKTRACE=full RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' \
./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" \
  --data "$PWD/../FalloutNV" --window windowed --size 1280x800 \
  --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps \
  2>&1 | tee "$HOME/nvforever-legacy-e005-gl-$(date +%Y%m%d-%H%M%S).log"
echo "Exit code: $?"
```

[план] Проверить в логе Intel IntegratedGpu/Gl, [Fifo], 1280x800, GL-001 warn и GL-002 skip только неподдерживаемых вариантов, отсутствие старых SSAO/R32Float errors, Quality row Low (или объяснённый Custom при override), Smooth terrain off. Меню ≥30 секунд, ввод, штатный выход, повторное меню с тем же профилем, затем New Game/3D, FPS и вода. Визуальный русский проверять отдельно. Hardware ещё не проверен. Не считать старые команды актуальными.


> Актуальный E005: E004 CI success и аппаратный GL/видимое меню достигнуты, но два вылета SSAO и R32Float. Не повторять E004 без новой гипотезы. Следующий hardware test только после реализации E005; см. TECHNICAL.md. Использовать отдельный каталог/профиль и сохранить E004.

Тестирует владелец на Ubuntu 26.10 и Intel Iris Pro 5200. WSLg/CI не подтверждают настоящий Haswell OpenGL. Использовать законно приобретённую игру; не загружать ESM/BSA/сохранения в публичный GitHub.


## Исторические самодостаточные команды запуска (E003–E004)

Каталоги E003/E004 и FalloutNV находятся рядом. Выполнять из каталога распакованного нужного релиза; `"$PWD/../FalloutNV"` — путь к соседней игровой папке, без зависимости от переменной предыдущего терминала. Если структура изменится, подставить полный фактический путь. Не публиковать личные абсолютные пути.

Проверка (если любой пункт не выполнен, сначала устранить его):
```bash
test -x ./nvforever-gl && test -d "$PWD/../FalloutNV" && test -d "$PWD/schemas/fnv" && test -d "$PWD/schemas/nif" && test -f "$PWD/schemas/script/functions.json" && echo "Launch paths OK"
```

### E003 — аппаратный Vulkan, облегчённый контроль

```bash
set -o pipefail

NVF_REPORTS=0 \
WGPU_BACKEND=vulkan \
WGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER=1 \
WGPU_ADAPTER_NAME="Intel" \
RUST_BACKTRACE=0 \
RUST_LOG=info \
NVFOREVER_HOME="$PWD/test-home-vulkan-intel" \
NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
./nvforever-gl \
  --esm-schema "$PWD/schemas/fnv" \
  --nif-schema "$PWD/schemas/nif" \
  --data "$PWD/../FalloutNV" \
  --window windowed \
  --size 1280x800 \
  --graphics vanilla \
  --msaa 1 \
  --upscaler off \
  --frame-generation off \
  --fps \
  2>&1 | tee "$HOME/nvforever-legacy-vulkan-low.log"

echo "Exit code: $?"
```

В UI выбрать Settings > Graphics > Quality > Low, раскрыть категорию; проверить Display: Anti-aliasing Off, Upscaler Off, Frame generation Off, Frame rate counter On. Штатно закрыть и повторить запуск для Smooth terrain. Сохранённые настройки проверять по UI и логу; Vanilla не равнозначен Low. Для дополнительного теста меньшего разрешения заменить только --size на 960x600. Команда проверена; Low и оконные 1280x800 подтверждены, производительность неудовлетворительная. Владелец отменил дальнейший тест ради FPS; команды сохранены справочно, не требовать запуска.


#### Справочно: коррекция сохранённого INI (повторный тест Vulkan отменён)

Предыдущий запуск Low был в итоге на 2880x1800 из-за включения Full screen; fps-counter=0 в INI переопределил --fps. При закрытом движке, из E003, сделать резервную копию и исправить только существующие строки:
```bash
ini="$PWD/test-home-vulkan-intel/NVForever.ini"
cp -a -- "$ini" "$ini.bak-$(date +%Y%m%d-%H%M%S)" && \
sed -i -E 's/^borderless=.*/borderless=0/; s/^resolution=.*/resolution=1280x800;desktop/; s/^fps-counter=.*/fps-counter=1/; s/^anti-aliasing=.*/anti-aliasing=Off/' "$ini" && \
grep -E '^(borderless|resolution|fps-counter|anti-aliasing|quality|smooth-terrain)=' "$ini"
```
Если строка отсутствует, проверить UI (не добавлять дубликат). Затем повторить каноническую Vulkan-команду выше, не включать Full screen. Проверить в логе `Quality row reads Low`, `surface 1280x800 physical`, terrain без smoothing; FPS в меню и стартовом интерьере. Сохранённые настройки могут переопределить CLI. Исправление проверено по исходникам, аппаратный результат пока неизвестен. Если Low всё ещё непригоден, отложить Vulkan и продолжить E004.

### E004 — первый аппаратный OpenGL (только после успешного CI)

Из отдельного каталога E004 после проверки контрольной суммы и ldd, в нативном Wayland:
```bash
set -o pipefail

NVF_REPORTS=0 \
WGPU_BACKEND=gl \
RUST_BACKTRACE=full \
RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' \
NVFOREVER_HOME="$PWD/test-home" \
NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
./nvforever-gl \
  --esm-schema "$PWD/schemas/fnv" \
  --nif-schema "$PWD/schemas/nif" \
  --data "$PWD/../FalloutNV" \
  2>&1 | tee "$HOME/nvforever-legacy-e004-gl.log"

echo "Exit code: $?"
```
Не применять Vulkan opt-in к GL. Сначала проверить display handle, EGL platform, AdapterInfo и present modes, видимый кадр. Команда пока не испытана на E004.


## Предварительная диагностика

```bash
glxinfo -B
eglinfo -B
vulkaninfo --summary
printf 'Session: %s\n' "$XDG_SESSION_TYPE"
```
Если утилит нет, установить соответствующие mesa-utils/vulkan-tools при необходимости. Версии драйвера, GPU, session type записать. Сохранить копию пользовательской конфигурации и тестировать на отдельной копии релиза. Точный путь NVForever.ini и команды запуска сверить с launcher/документацией данной версии, не править неизвестные ключи. Для первого теста vanilla/low, 1280×720, дополнительные эффекты выключены. По проверенному tools/release/nvforever.sh v0.9.1 официальный wrapper задаёт NVF_PLAY_SCRIPT_FUNCTIONS, --esm-schema и --nif-schema. Для эксперимента копировать wrapper и заменить только имя бинарника либо использовать эквивалентные аргументы ниже. Всегда NVF_REPORTS=0; передавать --data с путём к законной копии игры (использовать соседнюю папку либо явный реальный путь).

## Дешёвый тест готового релиза

До новой сборки допустимо проверить официальный Linux-бинарник v0.9.1 с WGPU_BACKEND=gl. Под Windows аналогичный тест завершился Unable to find a GPU; это не доказывает отсутствие GL в Linux-сборке. Из каталога релиза, с обычными аргументами и окружением официального launcher/script:
```bash
set -o pipefail
NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=full \
RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' \
./nvforever.sh --data "$PWD/../FalloutNV" 2>&1 | tee ~/nvforever-stock-gl.log
```
Проверенный официальный wrapper v0.9.1 не переопределяет WGPU_BACKEND. При желании отдельно диагностировать штатный Vulkan (vulkaninfo, реальный ICD; VK_LOADER_DRIVERS_SELECT='*hasvk*' только после проверки имени ICD и поддержки фильтра драйвером). Не смешивать результаты с GL.

## Legacy

E003 уже скачан и распакован владельцем; не скачивать повторно. Проверить локальный SHA256SUMS.txt из распакованного tar.gz, если ещё не проверен. Не выполнять strip до первого аппаратного теста. Использовать текущий unstripped бинарник рядом со схемами и ресурсами официального Linux-релиза v0.9.1. В Bash из каталога релиза (игра находится в соседнем каталоге FalloutNV; при другом расположении заменить путь):
```bash
set -o pipefail
NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=full \
RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' \
NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" \
--data "$PWD/../FalloutNV" 2>&1 | tee ~/nvforever-legacy-gl.log
```
После завершения или падения проверить код возврата (сразу после pipeline: `echo $?`), наличие аппаратного AdapterInfo, устройство и окно. Для первого теста сохранять полный диагностический лог; если логирование не применилось, проверить реализацию LogPlugin/настройки на точном SHA.

Если EGL/Wayland вызывает ошибку, отдельный тест XWayland (DISPLAY должен быть задан):
```bash
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=full \
RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' \
NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" \
--data "$PWD/../FalloutNV" 2>&1 | tee ~/nvforever-legacy-gl-x11.log
```
Проверить реальный backend, а не только значение переменной. Не выставлять WGPU_FORCE_FALLBACK_ADAPTER=0 как гарантию запрета программного рендеринга — обработку этого параметра нужно проверять отдельно.

## Уровни успеха

| ID | Проверка | Доказательство |
|---|---|---|
| T0 | Бинарник собран | CI success, SHA256, manifest |
| T1 | Аппаратный GL | AdapterInfo: Intel Haswell/Iris Pro, IntegratedGpu, backend Gl; исключить llvmpipe/lavapipe/CPU |
| T2 | Устройство и окно | успешная инициализация device, surface/present |
| T3 | Меню | видимый кадр, управляемый интерфейс |
| T4 | Новая игра | дом доктора Митчелла, текстуры, анимация |
| T5 | Внешний мир | ландшафт, освещение, NPC |
| T6 | Сохранение и загрузка | повторный запуск, независимое тестовое сохранение |
| T7 | Стабильность | длительная игровая сессия; время, число вылетов |
| T8 | Производительность | одинаковая сцена/разрешение, FPS, frametime, RAM, CPU/GPU; сравнить оригинал WineD3D |
| T9 | Регрессии | штатный Vulkan-путь на поддерживаемом GPU; если нет оборудования, явно untested |

При падении записать первую существенную ошибку, backtrace, последние успешные этапы, manifest, настройки, session type и точную команду. Не считать исчезновение ошибок доказательством визуальной корректности. При замерах отключить verbose logging, сравнивать одинаковые сцены и настройки, указать методику и длительность.

## Логи

До публикации вырезать домашние пути, имена, идентификаторы, токены, игровые данные; оставить технические фрагменты, версии и ошибки. Артефакты Actions имеют ограниченный срок хранения; существенные очищенные выводы перенести в EXPERIMENTS.md. Не публиковать полные логи без проверки.

## Обязательные требования следующей функциональной версии (решение владельца, 2026-12-11)

[наблюдение] E003: меню/настройки на английском, выбор языков не даёт нормально отображаемого русского, в списке есть знаки вопроса; русские строки DLC в логе имеют mojibake (например, типичный CP1251, прочитанный как западная кодировка). Причину не считать доказанной: проверить отдельно наличие/поиск lang и выбор locale, кодировку ESM/DLC/строк, шрифты и fallback/атлас глифов. Не считать исправление шрифта достаточным для исправления кодировки.

[требование] Следующая функциональная версия после изолированной проверки E004 должна включать исправление русской локализации: русский пункт выбора языка, русские меню и настройки, корректную кириллицу игрового текста/диалогов/сообщений без '?' или mojibake, сохранение выбора после перезапуска, английский fallback без регрессии. Проверить существующую реализацию и комплектность ресурсов lang, не публиковать игровые файлы. Если потребуется дополнить перевод, явно определить объём и лицензии. Причина и реализация пока не установлены.

[требование] В полноэкранном режиме выбирать ненативное разрешение независимо от списка физических видеорежимов Wayland (E003 видит лишь 2880x1800, один режим). Предлагаемые варианты для 16:10: 800x500, 960x600, 1280x800, 1440x900, 1680x1050, 1920x1200 и native. Предпочтительно использовать независимый размер внутреннего рендера с простым лёгким масштабированием на borderless surface; не требовать FSR/DLSS/compute, изучить существующий upscaler и blit до патча. Проверить корректное соотношение сторон, отсутствие обрезки, координаты мыши/UI, сохранение разрешения и возврат в оконный режим, фактическое уменьшение размера 3D render target (не только надпись меню), вывод физических и внутренних размеров в лог; сохранить Vulkan. Конкретный алгоритм и список режимов — предложение, не проверенная реализация.

[решение] Владелец отказался от повторного Vulkan-теста ради FPS; E003 завершён как функциональный, но субъективно непригодный по скорости baseline, численный FPS неизвестен. Не просить повторить без новой существенной гипотезы и согласования. Ближайший эксперимент E004 сохранять неизменным (проверка EGL/surface); после него реализовать оба обязательных требования отдельными обратимыми патчами для следующей функциональной сборки. Если E004 не проходит — сначала устранить блокер GL, не терять обязательные задачи. Сборка только CI. Исходники и workflow этим решением не изменены.

## E005 — критерии следующего аппаратного теста

После подтверждённого CI E005: отдельная распаковка, manifest/SHA/ldd, Wayland; из каталога E005 выполнить самодостаточный запуск по канонической E004 команде с отдельным профилем test-home-ru и отдельным логом E005, с `NVF_CODE_PAGE=1251 NVF_LANG_DIR="$PWD/lang"` и `set -o pipefail`. Не добавлять ещё не реализованные CLI флаги (в частности --quality low). При новых CLI изменениях обновить команду до передачи владельцу. Проверить:

1. Intel/IntegratedGpu/Gl, OwnedDisplayHandle, [Fifo], 1280x800, первый кадр, отсутствие прежних SSAO/R32Float errors (не только отсутствие crash).
2. Стабильное видимое меню и ввод, штатное закрытие и повторный запуск с тем же профилем/кэшем, затем новая игра/3D-сцена. При проблеме не перебирать все настройки; сохранить отдельные логи, exit code, первую существенную ошибку, состояние кэша.
3. Подтвердить, какие графические функции остались доступны; если временные guards, проверять startup logs и соответствие фактическому backend. Не включать неподдерживаемый эффект вслепую.
4. После стабильности проверить настоящий Low (mapped rows и restart, не просто название), FPS/отзывчивость, без повторного Vulkan FPS baseline. Проверить визуально русский интерфейс/кириллицу и позднее fullscreen scaling согласно обязательным критериям выше.
5. Никаких утверждений о полной поддержке OpenGL до проверки 3D, повторного запуска, используемых эффектов и производительности. CI и наличие окна — отдельные уровни успеха.
