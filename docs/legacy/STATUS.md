# Текущее состояние Legacy

Обновлено: 2026-12-11. Состояние: E003 подготовлен, ожидается первый ручной запуск; работающий OpenGL ещё НЕ получен.

## Репозиторий и база

- Форк: https://github.com/Avukatum/NVForever (public, доступ на запись проверен через GitHub).
- Upstream: https://github.com/LootJunkieAzza/NVForever.
- Ветка по умолчанию: main. Её исходная вершина перед документацией: `a3d1e95ab57411ce141c94b395a1372bd4c2ea00`.
- База первого эксперимента: upstream `v0.9.1`, commit `558acf9faadf0f5871709b6a565160ca96e4a5bc` (проверен через API upstream и форка). Annotated tag object: `ba089edbdb09ddabb4c0e1cafd76586ff0616aba` — не путать с commit.
- Тег v0.9.1 в форке не найден (404); исходный commit доступен. Создать рабочую ветку от commit SHA, не от main и не от объекта тега.
- В предыдущем анализе обнаружен релиз 0.9.2; не меняем базу до окончания первоначального эксперимента. Более новые версии проверять отдельно.
- Рабочая ветка: [`legacy-opengl`](https://github.com/Avukatum/NVForever/tree/legacy-opengl), head `558acf9faadf0f5871709b6a565160ca96e4a5bc`, создана и проверена 2026-12-11. Rust-исходники и lockfile не изменены.
- Workflow: [legacy-build.yml](https://github.com/Avukatum/NVForever/blob/9d88247e176d6a1c3c19b9483f17ad3ba58d388c/.github/workflows/legacy-build.yml), commit `9d88247e176d6a1c3c19b9483f17ad3ba58d388c`, workflow ID `450016030`, state `active` по API. Только workflow_dispatch с main; checkout legacy-opengl и строгая проверка SHA E003. Запуск Legacy ещё не выполнен.

## Выполнено / не выполнено

- [x] Сформулирована цель и требования.
- [x] Форк создан владельцем; права доступа подтверждены.
- [x] Проверена точная база и ключевые исходники v0.9.1.
- [x] Принято решение отказаться от локальной сборки и использовать GitHub Actions.
- [x] Подготовлена стартовая документация.
- [ ] Проверить готовую Linux-сборку с WGPU_BACKEND=gl (необязательно, дешёвый диагностический тест).
- [x] Создать legacy-opengl от точного commit.
- [x] Создать отдельный ручной workflow в форке (проверены регистрация, отсутствие release job и триггера публикации).
- [ ] Проверить Cargo feature graph и lockfile.
- [ ] Получить первый Linux-бинарник и сохранить build manifest/логи.
- [ ] Подтвердить реальный Intel IntegratedGpu / Gl под нативной Ubuntu.
- [ ] Получить окно/меню и загрузить 3D-сцену.
- [ ] Достичь стабильной игровой сессии, проверить Vulkan-регрессии и производительность.

## Ближайшее действие

**Владелец:** открыть [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml), нажать Run workflow → main → Run workflow. У connector нет операции первого dispatch; повторный запуск failed jobs здесь не помогает. **Следующая AI-сессия:** проверить runs workflow ID 450016030, получить run ID, jobs, логи и артефакты. Сначала проверить feature graph и результат --locked; если ошибка, исправлять только установленную причину. Если успех — скачать бинарник, проверить SHA256, выполнить T1–T3 по TESTING.md. До результата не менять исходники. При изменении ветки для нового эксперимента явно обновить фиксированный SHA в workflow и журнале. Не заменять документацию upstream.

## Блокеры и неизвестные

E003 не запущен. При добавлении workflow автоматически стартовали существующие upstream CI ([48818312484](https://github.com/Avukatum/NVForever/actions/runs/48818312484)) и game-data-guard ([48818313723](https://github.com/Avukatum/NVForever/actions/runs/48818313723)); при проверке CI выполнялся, job guard завершился success. Это не Legacy-сборка. Локальные upstream checks не выполнялись; workflow зарегистрирован GitHub и статически проверен, но команды не испытаны. Не измерено фактическое свободное место runner и расход диска Cargo. Не подтверждена компиляция GLES с данным lockfile. Не установлен бэкенд оригинальной Linux-сборки при прежнем вылете. Не доказана работоспособность GL на NVForever; успешный пример другого Bevy-приложения не доказательство. Нет аппаратного доступа к GPU через CI. Причина Linux-вылета пока неизвестна.

## Продолжение чата

Прочитать AGENTS.md, README.md, BUILD.md, TECHNICAL.md, TESTING.md и EXPERIMENTS.md; сверить реальный head и Actions с этой записью. После каждого эксперимента обновлять этот файл (точная ветка/SHA, run ID, состояние, следующий шаг). Не отмечать задачу выполненной до проверки.
