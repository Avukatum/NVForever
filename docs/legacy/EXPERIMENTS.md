# Журнал экспериментов и решений

Статусы: [код] — проверено в исходниках/репозитории, [наблюдение] — сообщённый результат теста, [гипотеза] — непроверенное объяснение, [план] — будущее действие. Исторические результаты ниже перенесены из рабочего описания владельца; полных первичных логов в форке пока нет. Не путать их с новыми измерениями.

## E000 — исходная диагностика (до 2026-12-11)

- [наблюдение] NVForever 0.9.1 под Windows 10 LTSC 19044: сильные тормоза даже в главном меню. Intel driver 10.18.15.4240, WDDM 2.0, dxdiag FL 11_1 и ниже. При WGPU_BACKEND=dx12: AdapterInfo name Microsoft Basic Render Driver, device_type Cpu, backend Dx12, driver 10.0.19041.7811. Предупреждение software rendering. Это объясняет тормоза при данном тесте.
- [гипотеза] Возможная причина отказа аппаратного DX12 — Resource Binding Tier 1 вместо Tier 2; не измерено. Более поздние драйверы Intel отключали DX12 Haswell, но установленный драйвер старее; не считать это установленной причиной.
- [наблюдение] Windows WGPU_BACKEND=gl: данные загружены, подготовка 4.31 с, затем panic vendor/bevy_render/src/renderer/mod.rs:315:36, Unable to find a GPU! Это не доказывает состав Linux-бинарника.
- [наблюдение] Нативная Ubuntu: меню лучше, вылет новой игры/загрузки сохранения. Бэкенд и причина не установлены.
- [наблюдение] OpenGL WineD3D работает с оригинальными Fallout 3/New Vegas; использовались VK_LOADER_DRIVERS_DISABLE="*", WINE_D3D_CONFIG="renderer=gl", WINEDLLOVERRIDES="d3d9=b". Это не доказательство поддержки Bevy GL.
- [решение] Не повторять диагностику Windows без причины. Не пытаться получить отсутствующий compile-time backend только правкой INI.

## E001 — выбор направления и отказ от локальной сборки (2026-12-11)

- [код] v0.9.1 в engine/nvforever/Cargo.toml включает vulkan, bevy_render предусматривает gles. Обработка WGPU_BACKEND и условное создание Vulkan instance подтверждены; остальной путь требует проверки. Точные ссылки в TECHNICAL.md.
- [наблюдение] Владелец сообщил, что не располагает 40 ГБ под локальную сборку; локальный Rust/WSL не является предпочтительным или обязательным.
- [решение] Использовать бесплатные стандартные GitHub Actions, собирать только nvforever и переносить бинарник. Не считать размер исходников равным месту компиляции. Не переходить на 0.9.2 до базового эксперимента.

## E002 — создание форка и старт документации (2026-12-11)

- [код] Владелец создал public https://github.com/Avukatum/NVForever; connector подтвердил push/admin. main до документации: a3d1e95ab57411ce141c94b395a1372bd4c2ea00.
- [код] Upstream tag v0.9.1 указывает на commit 558acf9faadf0f5871709b6a565160ca96e4a5bc; этот commit читается и в форке. Сам тег в форке не найден. Upstream release.yml использует ubuntu-24.04 и Rust stable. Присутствуют отдельные root/engine workspace.
- [решение] Документы в main, будущая legacy-opengl от точного commit; не менять существующие исходники и workflows. Будущий отдельный workflow только manual dispatch, минимальные permissions.
- [план] Создать ветку и workflow, проверить дерево Cargo, запустить сборку. Ни CI, ни аппаратный GL пока не тестировались. Точка продолжения — STATUS.md.

## E003 — создание рабочей ветки и облачной сборки (2026-12-11, MSK)

- [код] До начала main = `2b6e5ea8cee8b2dc525bcc7376dafaf2f07f4f82`; существовала только main, Actions runs = 0. Прочитаны AGENTS.md, вся документация Legacy, CLAUDE.md, точные Cargo.toml, Cargo.lock, release.yml, ci.yml и скрипты release на базе 0.9.1.
- [код] Создана и проверена ветка legacy-opengl от `558acf9faadf0f5871709b6a565160ca96e4a5bc`. В ней не менялись исходники. Lockfile уже содержит wgpu/wgpu-core/wgpu-hal 30.0.1, glow 0.17.0, khronos-egl 6.0.0; это не доказывает успешное разрешение активных features. В wgpu-hal предусмотрена gles.
- [код] Добавлен [manual workflow](https://github.com/Avukatum/NVForever/commit/9d88247e176d6a1c3c19b9483f17ad3ba58d388c) на main, workflow ID 450016030, API state active. Статическая сверка: только workflow_dispatch, contents: read, 4 uses с полными SHA (checkout, Rust toolchain, два upload-artifact), проверка точного source SHA, отсутствие публикации релизов.
- [решение] Не принимать произвольный ref: разрешён только main как управляющая ветка, legacy-opengl на фиксированном SHA как источник. ubuntu-24.04, Rust stable (версия будет записана), --locked, wgpu/gles + Vulkan, -j 4, 90 min, без cache и без изменения release profile. Сохраняются feature graphs, build log, ресурсы, glibc, manifest, SHA256 и лицензии. Упаковка использует upstream генератор notices с metadata GLES. Успешная сборка и notices пока не проверены.
- [код] Добавление workflow запустило неизменённые upstream [ci 48818312484](https://github.com/Avukatum/NVForever/actions/runs/48818312484) и [game-data-guard 48818313723](https://github.com/Avukatum/NVForever/actions/runs/48818313723). На момент проверки первый выполнялся; guard job success. Не считать их результатом E003. Локальные release Python checks не запускались; действующий upstream CI может их выполнить.
- [блокер] В текущем GitHub connector отсутствует операция workflow_dispatch. Legacy run ID и артефактов нет; T0–T9 untested. Не пытаться обходить ограничение. Владелец запускает [workflow](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) с main. Следующий шаг — прочитать конкретный run и разобрать первую ошибку либо проверить артефакт на Haswell. До получения доказательств не менять Rust.

## E003 — результат облачной сборки (2026-12-11)

- [код] [Run 48818847415](https://github.com/Avukatum/NVForever/actions/runs/48818847415), job 150101858523: success, 2026-12-11. Source SHA 558acf9faadf0f5871709b6a565160ca96e4a5bc; workflow head 36a3c75e1ac04f30e5c5a0253e109d321eeb55d5. Rust 1.100.1, Cargo 1.100.1; release build 28m 52s. Stock graph shows vulkan; experimental graph adds wgpu/gles (command-line) and wgpu-hal gles while retaining vulkan. --locked build and lockfile diff check passed. ELF x86-64, glibc 2.39, ldd check passed. Disk free 85G before, 76G after; engine/target 7.3G, cargo registry 493M. Packaging/license check passed.
- [код] [Бинарный ZIP](https://github.com/Avukatum/NVForever/actions/runs/48818847415/artifacts/16544870507) (289462029 bytes, SHA256 ZIP `47a06d056f243a618695b4e5bd44c5564557cb08330f0db020acda8c66b2676b`); [диагностика](https://github.com/Avukatum/NVForever/actions/runs/48818847415/artifacts/16543718996) (21773 bytes, SHA256 ZIP `2838f5be3185af65c0598febb8ca8acb7742397faf4426a5a01fa00febc7a88b`). Срок хранения до 2026-12-18 16:24 UTC. SHA256 самого tar.gz и бинарника находятся в соответствующих SHA256SUMS.txt внутри ZIP и tar.gz; сами значения не извлекались.
- [решение] T0 пройден. T1–T9 untested. Следующий шаг: нативный аппаратный тест Intel Iris Pro 5200 по TESTING.md, не менять код до получения результата. Не делать вывод об играбельности из успеха компиляции.

## E003 — корректировка упаковки следующих сборок (2026-12-11)

- [код] В закреплённом upload-artifact @cf430e030ddbb5b0abf93d22962f4752f3646cd9 предусмотрен параметр archive: false: загрузка одного файла без ZIP; имя артефакта равно имени файла. Проверены action.yml и README.
- [решение] По требованию владельца следующие бинарные артефакты скачиваются напрямую как один стандартный Linux .tar.gz (actions/upload-artifact v7, `archive: false`, один файл; имя артефакта равно имени файла). Сохраняются executable bit, лицензии, manifest, внутренний SHA256SUMS.txt для бинарника. SHA256 tar.gz публикуется в логе и отдельной диагностике. Формат диагностики не меняется. Старый E003 ZIP неизменен; новый формат проверен по action.yml/README закреплённой версии, но ещё не испытан в новом run. Повторную компиляцию ради упаковки не запускать.
- [код] Изменены только legacy-build.yml и документация в main. Исходная ветка legacy-opengl и команды компиляции не изменены. Результат T0 остаётся действительным; T1–T9 не выполнены. Новый run отсутствует, проверка фактического скачивания отложена до следующей необходимой сборки.

## E003 — уменьшение размера распространяемого ELF (2026-12-11)

- [наблюдение/код] Владелец сообщил: распакованный E003 nvforever-gl занимает около 1.5 ГБ (точный размер и секции ещё не измерены на его машине). Проверено: upstream engine/Cargo.toml v0.9.1 задаёт release debug = "line-tables-only"; CI E003 сообщает with debug_info, not stripped. Основная гипотеза — отладочные секции и обычные символы, а не только GLES; вклад секций и точное сравнение с официальным Linux ELF ещё не измерены. В следующих сборках сохраняем исходный release profile и применяем GNU strip --strip-debug только к копии для распространения. Обычная таблица символов остаётся для имён функций; исходные строки могут отсутствовать в backtrace. Для специальных диагностических сборок manual input keep_debug_info=true пропускает strip (по умолчанию false). CI записывает размер в байтах до/после, readelf -SW обоих вариантов, повторно проверяет ldd упакованного файла, затем вычисляет SHA256. Реальный выигрыш ещё не измерен. Не запускать повторную сборку только ради размера: текущий E003 годится для первого аппаратного теста. При желании локально сделать копию и strip --strip-debug, не трогая исходный бинарник; проверить исходную контрольную сумму до изменения.
- [решение] Не менять Rust, Cargo.lock, release profile, GLES/Vulkan или исходную ветку. Новый workflow не запускался; новый размер и сохранение имён в реальном backtrace ещё не проверены. T0 относится к старому E003, T1–T9 не выполнены.

## E003 — передача на первое аппаратное тестирование (2026-12-11)

- [наблюдение] Владелец уже скачал и распаковал E003 (~1,5 ГБ); локальный strip ещё не выполнялся, результаты Ubuntu отсутствуют.
- [решение] Использовать существующий unstripped файл для первого T1–T3. Не требовать повторного скачивания или сборки. В BUILD.md добавлена инструкция локального strip на отдельный выходной файл; оригинал сохраняется. Уменьшение размера и измерение эффекта на следующей сборке остаются задачами, а не подтверждёнными результатами.
- [план] В STATUS.md добавлены отложенные задачи по размеру ELF и упаковке, в HANDOFF.md — готовый промпт нового чата. Владелец уточнил, что речь только об уменьшении бинарника, а не журнала; требование сокращать диагностические логи отменено, полный RUST_BACKTRACE и debug-фильтр сохранены.
- [код] В предыдущих коммитах de883810997582f98709adf3f665708cf915d3c4 и 514b6081cc67aca97280295eac79cbde7dbd9095 изменена упаковка будущих сборок (один tar.gz, strip debug по умолчанию); эти изменения ещё не испытаны. Текущий T0 — успешный run 48818847415; T1–T9 untested. В этом коммите меняется только документация.

## Шаблон новой записи

```text
E00X — название, дата (UTC или указать зону)
Гипотеза / цель:
Upstream base, branch, commit SHA:
Изменённые файлы и commit / PR:
Точная команда, toolchain, окружение:
Actions run ID / URL, artifact SHA256 (если есть):
Тест ID (T0–T9), оборудование, конфигурация:
Фактический результат [код/наблюдение]:
Ключевой очищенный фрагмент ошибки:
Интерпретация [гипотеза], альтернативы:
Решение / откат:
Следующий минимальный шаг:
```

Заполнять после каждого существенного эксперимента, включая неудачный. Сохранять ссылки на постоянные коммиты, а не только временные Actions artifacts. Если результат неизвестен, писать untested. Обновлять STATUS.md. Не переписывать историю так, будто неудачных попыток не было.

## E003 — протокол первого аппаратного теста подготовлен (2026-12-11, MSK)

- [код] Повторно проверены GitHub: main `c504f8d827aee7b9105f3e048cc6fc441e93185b`, legacy-opengl `558acf9faadf0f5871709b6a565160ca96e4a5bc`; E003 Actions 48818847415 success. Перепроверен официальный `tools/release/nvforever.sh` v0.9.1: скрипт устанавливает NVF_PLAY_SCRIPT_FUNCTIONS и передаёт схемы.
- [наблюдение] Владелец уже распаковал исходный unstripped ELF около 1.5 ГБ и перешёл в нативную Ubuntu, но журнал аппаратного запуска пока отсутствует. T1–T3 остаются **untested**, как и T4–T9.
- [план/команда] Предварительно `glxinfo -B`, `eglinfo -B`, `echo "$XDG_SESSION_TYPE"`, `file nvforever-gl`, `ldd nvforever-gl`, проверить schemas и путь к законным игровым ресурсам. Из каталога Linux-релиза 0.9.1: `set -o pipefail; NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=full RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" ./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" --data "$GAME_DIR" 2>&1 | tee "$HOME/nvforever-legacy-gl.log"; echo "Exit code: $?"`. Проверить hardware AdapterInfo и не путать GL с программным llvmpipe.
- [решение] Пока без патчей и сборки; strip отложен. Следующее действие — анализ фактических логов, только после этого новый минимальный эксперимент или точечное исправление.

## E003 — предварительная диагностика Haswell (2026-12-11, MSK)

- [наблюдение] Нативная сессия Wayland, X11 DISPLAY также доступен. glxinfo -B: direct rendering Yes, Accelerated yes, Intel Iris Pro P5200 HSW GT3 (8086:0d26), Mesa 26.2.4-1ubuntu1, OpenGL core/compat 4.6, GLES 3.2, unified memory, reported 1536 MB. eglinfo -B: EGL 1.5, аппаратный Intel на GBM, Wayland, X11, surfaceless и Device #0; Device #1 — отдельный llvmpipe (LLVM 22.1.8), не активный основной renderer. Драйверный preflight успешен; это не подтверждает AdapterInfo самого wgpu.
- [наблюдение] ELF E003: 1.4 GiB по ls -lh, x86-64 PIE, dynamically linked, BuildID a8031db864c0af70051761de2baa1728107d6740, with debug_info, not stripped. ldd: `libssl.so.3 => not found`, `libcrypto.so.3 => not found`. В извлечённом каталоге E003 отсутствуют schemas/fnv, schemas/nif, schemas/script/functions.json.
- [код] Workflow фактического run 48818847415 (main SHA 36a3c75e1ac04f30e5c5a0253e109d321eeb55d5) упаковывал только nvforever-gl, LICENSE, LEGAL.md, third-party notices, manifest и checksum; schemas/lang не включались. Upstream release.yml v0.9.1 копирует schemas и lang, README-release.md описывает требования и NVFOREVER_HOME. Это ожидаемый состав бинарного артефакта, но препятствие для автономного запуска. Ubuntu 26.10 предоставляет libssl3t64: https://packages.ubuntu.com/en/stonking/libssl3t64.
- [план] Установить `sudo apt install libssl3t64`, проверить ldd повторно; найти уже имеющийся официальный релиз 0.9.1 и скопировать только schemas и lang в экспериментальный каталог либо получить отсутствующие ресурсы из точного исходного SHA 558acf9faadf0f5871709b6a565160ca96e4a5bc. Затем запуск E003 по TESTING.md, предпочтительно с отдельным NVFOREVER_HOME для тестовых настроек/сохранений. Не менять Mesa, не переходить на X11 без конкретной ошибки. T1–T9 ещё не выполнялись, двигатель пока не запускался; T0 success. Установка библиотеки и наличие ресурсов ещё не подтверждены.
- [план] Для будущей необходимой сборки рассмотреть включение schemas/lang из того же source SHA и документирование runtime-зависимостей (OpenSSL 3 ABI). Не запускать новую сборку ради этого, не менять текущий ELF. Размер и strip отложены.

## E003 — устранение runtime-блокера (2026-12-11, MSK)

- [наблюдение] Установлен Ubuntu 26.10 libssl3t64:amd64 3.5.5-1ubuntu6 из локального установочного носителя. ldd для nvforever-gl теперь успешно разрешает libssl.so.3 и libcrypto.so.3 в /usr/lib/x86_64-linux-gnu; строк not found в повторной проверке нет. Блокер динамических зависимостей устранён.
- [наблюдение] Найдена локальная Windows-сборка официального v0.9.1, содержащая schemas/script/functions.json. Копирование schemas/lang ещё не подтверждено.
- [план] Скопировать schemas и lang из локального v0.9.1, проверить пути и sha256sum -c SHA256SUMS.txt. Использовать текущий unstripped ELF с параметрами TESTING.md и NVFOREVER_HOME="$PWD/test-home" для изоляции настроек и сохранений (переменная документирована upstream README-release.md v0.9.1). Первый запуск в Wayland, без переопределений Mesa; сохранить полный лог. При ошибке определить первый блокер по фактическому выводу.
- [статус] T0 success, системный GL/EGL preflight success, ldd blocker resolved. T1–T9 ещё не проверены. Не менять исходники и не пересобирать; strip отложен.

## E003 — первый аппаратный запуск Wayland: T1 PASS, T2 FAIL (2026-12-11, MSK)

- [наблюдение] Скопированы schemas/lang из локального официального Windows v0.9.1; SHA256SUMS.txt: nvforever-gl OK. Запуск существующего ELF по TESTING.md с NVFOREVER_HOME на отдельном тестовом каталоге, NVF_REPORTS=0, WGPU_BACKEND=gl, полный backtrace и debug-фильтр. Ubuntu 26.10, Mesa 26.2.4-1ubuntu1, нативный Wayland. Run 48818847415, source 558acf9faadf0f5871709b6a565160ca96e4a5bc. Бинарник не менялся.
- [наблюдение] wgpu Instance::new: created Gl backend; AdapterInfo: Mesa Intel(R) Iris(R) Pro Graphics P5200 (HSW GT3), vendor 32902, IntegratedGpu, backend Gl, driver_info 4.6 (Core Profile) Mesa 26.2.4-1ubuntu1. T1 PASS, реальный аппаратный GL, не llvmpipe. Device/queue созданы (Configured wgpu adapter Limits/Features после request device). Например max_texture_dimension_2d=16384, max_sampled_textures_per_shader_stage=16, max_binding_array_elements_per_shader_stage=0. CPU preprocessing fallback сработал, FSR/DLSS/frame generation недоступны/отключены, native rendering; аудио открыто. Игровые данные/скрипты подготовлены, окно 1280x800 создано по логам, main menu open по логам, но видимый кадр и ввод не подтверждены. Quality default Very High. T2 частично (device OK, surface/present FAIL), T3 unverified, T4–T9 untested.
- [наблюдение] EGL: No (or unknown) windowing system ... Using surfaceless platform; native-render и presentation: No config found, off-screen succeeds. RequestAdapterOptions compatible_surface: None. Далее frame pace: the surface (Gl) supports present modes []; Render thread panic at vendor/bevy_render/src/view/window/mod.rs:835:13: Fallback system failed to choose present mode. This is a bug. Mode: AutoVsync, Options: []. Backtrace create_surfaces at :674 -> present_mode :834. Exit code 1. Не публикуем полный лог и личные пути.
- [код] На точном SHA engine/vendor/bevy_render/src/renderer/mod.rs:206–210 InstanceDescriptor display: None; :250–266 surface создаётся только при наличии первичного window handle. engine/vendor/wgpu-hal/src/gles/egl.rs:846–864 при отсутствии распознанного display handle явно выбирает EGL_PLATFORM_SURFACELESS_MESA; :452 выбирает config и supports_native_window; :978–985 surface.presentable наследуется от supports_native_window. engine/vendor/wgpu-hal/src/gles/adapter.rs:1333–1383 возвращает capabilities только при presentable, иначе None; Linux GL при пригодной поверхности сообщает Fifo. engine/vendor/bevy_render/src/view/window/mod.rs:673–674,804–840 ожидает непустой список, panic если ни один fallback не найден; далее :686 ожидает формат. Это сильное объяснение причины, не доказательство корректности будущего исправления.
- [решение] Не подставлять фиктивный Fifo, не отключать validation, не менять VSync/quality или Mesa как лечение пустых capabilities. Следующий дешёвый контроль E003 — тот же ELF через XWayland (`env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET`, DISPLAY задан) с отдельным логом, остальное без изменений. По коду ожидаем, что display: None может дать тот же surfaceless и panic; при подтверждении E004 — передать реальный owned display handle при GL instance init до выбора адаптера, исследовать жизненный цикл Bevy/Winit и API wgpu 30. Vulkan оставить неизменным, проверить точный SHA перед патчем. Не начинать сборку до результата контрольного запуска. Strip по-прежнему отложен.

## E003 — контроль XWayland: тот же блокер (2026-12-11, MSK)

- [наблюдение] Тот же проверенный unstripped ELF из run 48818847415, source 558acf9faadf0f5871709b6a565160ca96e4a5bc, запуск с `env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET`, прочее без изменений. Winit явно сообщает linux::x11::window; адаптер Intel Iris Pro P5200 IntegratedGpu / Gl, Mesa 26.2.4-1ubuntu1; device создан, CPU preprocessing fallback работает, окно 1280x800. EGL снова выбрал surfaceless, native-render/presentation No config found, off-screen успешен; compatible_surface: None. Present modes []; AutoVsync fallback panic в bevy_render/src/view/window/mod.rs:835:13; exit 1. T1 PASS повторно; T2 device PASS / surface FAIL, T3 неподтверждён. XWayland не исправляет проблему. Полный лог остаётся локально.
- [код] В точном исходнике bevy_winit/src/lib.rs:149–170 WinitPlugin создаёт event loop и публикует DisplayHandleWrapper(event_loop.owned_display_handle()) до появления окна. wgpu 30.0.1 InstanceDescriptor.display ожидает owned display для GLES; документация: https://docs.rs/wgpu/30.0.1/wgpu/struct.InstanceDescriptor.html#structfield.display. Trait WgpuHasDisplayHandle — HasDisplayHandle + Debug + Send + Sync + 'static; Winit OwnedDisplayHandle Clone и реализует HasDisplayHandle. Ранее проверенная цепочка surfaceless -> непригодная поверхность -> пустые caps подтверждается обоими логами. Не подделывать capabilities и не отключать validation.

## E004 — передача Winit display в GLES (2026-12-11, MSK)

- [код] Коммит [ca83e9e7857460abae63100ce49e00910ece94b8](https://github.com/Avukatum/NVForever/commit/ca83e9e7857460abae63100ce49e00910ece94b8) в legacy-opengl, единственный коммит поверх 558acf9faadf0f5871709b6a565160ca96e4a5bc, 4 Rust-файла, 49 добавленных строк: engine/nvforever/src/main.rs, engine/vendor/bevy_render/src/lib.rs, settings.rs, renderer/mod.rs. Linux-only LegacyDisplayPlugin перед RenderPlugin клонирует уже существующий Winit DisplayHandleWrapper; NvfDisplayHandle resource передаёт ownership через insert_future_resources -> create_render -> initialize_renderer; InstanceDescriptor.display заполняется при GL без Vulkan, в остальных случаях остаётся None. Диагностическое сообщение `legacy: providing Winit owned display handle to GLES instance` или warning при отсутствии. Не добавлены зависимости, Cargo.lock, wgpu-hal, present_mode и Vulkan path неизменны. GitHub compare подтвердил только четыре файла. Патч не компилировался; возможны ошибки типов/порядка плагинов, аппаратный результат неизвестен.
- [код] Workflow [df594c2d293979e051abe79e3d01a497beb69f3a](https://github.com/Avukatum/NVForever/commit/df594c2d293979e051abe79e3d01a497beb69f3a) на main: E004, строго ожидается LEGACY_SOURCE=ca83e9e7857460abae63100ce49e00910ece94b8, LEGACY_BASE=558acf9faadf0f5871709b6a565160ca96e4a5bc сохранён в manifest; те же --locked, wgpu/gles + Vulkan, ubuntu-24.04, manual dispatch. Артефакт nvforever-legacy-e004-linux-x86_64.tar.gz без ZIP; теперь добавляются собственные schemas/lang из того же SHA (не игровые данные). Временно keep_debug_info=true по умолчанию для E004; strip отложен до окончания диагностики, параметр доступен. Изменения упаковки и размер ещё не испытаны.
- [блокер] Connector не предоставляет workflow_dispatch; E004 run ещё не запущен. Владелец запускает с main https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml с keep_debug_info=true. Затем проверить CI и manifest, только после успеха скачать E004, распаковать отдельно от E003, проверить checksum/ldd. Первый E004 аппаратный тест — нативный Wayland, прежние GL/лог-параметры, отдельный test-home и отдельный лог. Ожидаемые признаки: legacy display message, Using Wayland platform, непустые caps (Fifo), Intel/Gl, первый видимый кадр. Если сработало — XWayland и следующий конкретный блокер; если нет — изучить первую ошибку. Не объявлять E004 успешным до CI и T2/T3. E003 хранить неизменным для отката.

## E003 — дополнительный контроль Vulkan (2026-12-11)

- [план] По инициативе владельца проверить аппаратный Vulkan на том же E003 ELF (run 48818847415, source 558acf9faadf0f5871709b6a565160ca96e4a5bc), содержащем GLES и Vulkan. Это контроль исходной реализации Vulkan на Haswell, не регрессионный тест E004.
- [план] `vulkaninfo --summary`; затем из каталога E003 `NVF_REPORTS=0 WGPU_BACKEND=vulkan RUST_BACKTRACE=full RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' NVFOREVER_HOME="$PWD/test-home-vulkan" NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" ./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" --data "$GAME_DIR" 2>&1 | tee "$HOME/nvforever-legacy-vulkan.log"` (GAME_DIR — существующий каталог игры, set -o pipefail). Нативный Wayland, без overrides драйвера, отдельный профиль. Проверить AdapterInfo (Intel/IntegratedGpu/Vulkan, не CPU), создание device/surface, меню или первую ошибку. Результатов пока нет. E004 GL patch и workflow не изменять ради этого контроля.
