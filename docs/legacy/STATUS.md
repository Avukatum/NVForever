# Текущее состояние Legacy

Обновлено: 2026-12-11. Состояние: E003: T0 успешно пройден; аппаратный OpenGL ещё НЕ подтверждён.

## Репозиторий и база

- Форк: https://github.com/Avukatum/NVForever (public, доступ на запись проверен через GitHub).
- Upstream: https://github.com/LootJunkieAzza/NVForever.
- Ветка по умолчанию: main. Её исходная вершина перед документацией: `a3d1e95ab57411ce141c94b395a1372bd4c2ea00`.
- База первого эксперимента: upstream `v0.9.1`, commit `558acf9faadf0f5871709b6a565160ca96e4a5bc` (проверен через API upstream и форка). Annotated tag object: `ba089edbdb09ddabb4c0e1cafd76586ff0616aba` — не путать с commit.
- Тег v0.9.1 в форке не найден (404); исходный commit доступен. Создать рабочую ветку от commit SHA, не от main и не от объекта тега.
- В предыдущем анализе обнаружен релиз 0.9.2; не меняем базу до окончания первоначального эксперимента. Более новые версии проверять отдельно.
- Рабочая ветка: [`legacy-opengl`](https://github.com/Avukatum/NVForever/tree/legacy-opengl), head `558acf9faadf0f5871709b6a565160ca96e4a5bc`, создана и проверена 2026-12-11. Rust-исходники и lockfile не изменены.
- Workflow: [legacy-build.yml](https://github.com/Avukatum/NVForever/blob/main/.github/workflows/legacy-build.yml), исходный commit `9d88247e176d6a1c3c19b9483f17ad3ba58d388c`, workflow ID `450016030`, state `active` по API. Только workflow_dispatch с main; checkout legacy-opengl и строгая проверка SHA E003. Legacy run 48818847415 завершился success.

## Выполнено / не выполнено

- [x] Сформулирована цель и требования.
- [x] Форк создан владельцем; права доступа подтверждены.
- [x] Проверена точная база и ключевые исходники v0.9.1.
- [x] Принято решение отказаться от локальной сборки и использовать GitHub Actions.
- [x] Подготовлена стартовая документация.
- [ ] Проверить готовую Linux-сборку с WGPU_BACKEND=gl (необязательно, дешёвый диагностический тест).
- [x] Создать legacy-opengl от точного commit.
- [x] Создать отдельный ручной workflow в форке (проверены регистрация, отсутствие release job и триггера публикации).
- [x] Проверить Cargo feature graph и lockfile.
- [x] Получить первый Linux-бинарник и сохранить build manifest/логи.
- [ ] Подтвердить реальный Intel IntegratedGpu / Gl под нативной Ubuntu.
- [ ] Получить окно/меню и загрузить 3D-сцену.
- [ ] Достичь стабильной игровой сессии, проверить Vulkan-регрессии и производительность.

## E003 — результат

[Run 48818847415](https://github.com/Avukatum/NVForever/actions/runs/48818847415), job 150101858523: success, 2026-12-11. Source SHA 558acf9faadf0f5871709b6a565160ca96e4a5bc; workflow head 36a3c75e1ac04f30e5c5a0253e109d321eeb55d5. Rust 1.100.1, Cargo 1.100.1; release build 28m 52s. Stock graph shows vulkan; experimental graph adds wgpu/gles (command-line) and wgpu-hal gles while retaining vulkan. --locked build and lockfile diff check passed. ELF x86-64, glibc 2.39, ldd check passed. Disk free 85G before, 76G after; engine/target 7.3G, cargo registry 493M. Packaging/license check passed.

[Бинарный ZIP](https://github.com/Avukatum/NVForever/actions/runs/48818847415/artifacts/16544870507) (289462029 bytes, SHA256 ZIP `47a06d056f243a618695b4e5bd44c5564557cb08330f0db020acda8c66b2676b`); [диагностика](https://github.com/Avukatum/NVForever/actions/runs/48818847415/artifacts/16543718996) (21773 bytes, SHA256 ZIP `2838f5be3185af65c0598febb8ca8acb7742397faf4426a5a01fa00febc7a88b`). Срок хранения до 2026-12-18 16:24 UTC. SHA256 самого tar.gz и бинарника находятся в соответствующих SHA256SUMS.txt внутри ZIP и tar.gz; сами значения не извлекались.

## Формат следующих сборок

По требованию владельца следующие бинарные артефакты скачиваются напрямую как один стандартный Linux .tar.gz (actions/upload-artifact v7, `archive: false`, один файл; имя артефакта равно имени файла). Сохраняются executable bit, лицензии, manifest, внутренний SHA256SUMS.txt для бинарника. SHA256 tar.gz публикуется в логе и отдельной диагностике. Формат диагностики не меняется. Старый E003 ZIP неизменен; новый формат проверен по action.yml/README закреплённой версии, но ещё не испытан в новом run. Повторную компиляцию ради упаковки не запускать.

## Размер следующих сборок

Владелец сообщил: распакованный E003 nvforever-gl занимает около 1.5 ГБ (точный размер и секции ещё не измерены на его машине). Проверено: upstream engine/Cargo.toml v0.9.1 задаёт release debug = "line-tables-only"; CI E003 сообщает with debug_info, not stripped. Основная гипотеза — отладочные секции и обычные символы, а не только GLES; вклад секций и точное сравнение с официальным Linux ELF ещё не измерены. В следующих сборках сохраняем исходный release profile и применяем GNU strip --strip-debug только к копии для распространения. Обычная таблица символов остаётся для имён функций; исходные строки могут отсутствовать в backtrace. Для специальных диагностических сборок manual input keep_debug_info=true пропускает strip (по умолчанию false). CI записывает размер в байтах до/после, readelf -SW обоих вариантов, повторно проверяет ldd упакованного файла, затем вычисляет SHA256. Реальный выигрыш ещё не измерен. Не запускать повторную сборку только ради размера: текущий E003 годится для первого аппаратного теста. При желании локально сделать копию и strip --strip-debug, не трогая исходный бинарник; проверить исходную контрольную сумму до изменения.

## Ближайшее действие

Владелец скачивает ZIP, проверяет SHA256 tar.gz, распаковывает его отдельно, проверяет SHA256 nvforever-gl и копирует бинарник в отдельную копию официального Linux-релиза v0.9.1. Затем нативная Ubuntu, WGPU_BACKEND=gl, NVF_REPORTS=0, --data и параметры схем по TESTING.md. Предоставить AdapterInfo и первую существенную ошибку либо результат T1–T3. Не менять Rust до аппаратного теста. Опциональный stock GL test не обязателен.

## Блокеры и неизвестные

T1–T9 не выполнены. CI не подтверждает совместимость реального Haswell, создание device/surface, рендеринг или производительность. Причина прежнего Linux-вылета неизвестна. Штатные upstream ci 48818312484 и game-data-guard 48818313723, 48818614073 также success, но не заменяют Legacy hardware tests. 

## Продолжение чата

Прочитать AGENTS.md, README.md, BUILD.md, TECHNICAL.md, TESTING.md и EXPERIMENTS.md; сверить реальный head и Actions с этой записью. После каждого эксперимента обновлять этот файл (точная ветка/SHA, run ID, состояние, следующий шаг). Не отмечать задачу выполненной до проверки.
