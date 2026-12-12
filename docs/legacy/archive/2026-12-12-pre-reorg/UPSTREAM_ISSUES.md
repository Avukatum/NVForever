# Реестр проблем для передачи разработчикам NVForever (upstream)

## Дополнение 2026-12-12 — GL-009 / UP-007, известное ограничение Naga GLSL

Категория: upstream limitation, кандидат к передаче (не отправлен). E007 hardware: Intel Iris Pro P5200, Mesa 26.2.4 GL 4.6, alpha blend pipeline fails on WGSL raw depth textureLoad. Vendor Naga 30.0.1 явно отвергает операцию; актуальный trunk сохраняет запрет. Существующие обсуждения [wgpu #7361](https://github.com/gfx-rs/wgpu/issues/7361), [Bevy #21300](https://github.com/bevyengine/bevy/issues/21300), [wgpu #10878](https://github.com/gfx-rs/wgpu/issues/10878), [PR #11231](https://github.com/gfx-rs/wgpu/pull/11231) (merged NEAREST), [Bevy #23061](https://github.com/bevyengine/bevy/issues/23061). Не создавать дубликат и не отправлять ничего без поручения. E008 experimental patch 74e372a7423220815cef32d34c0a3a9f2b3c14c4, тест 98a83ddc1fcd758b606411fe7f70035296515949, CI/hardware pending; direct raw-only desktop D2/array/MSAA, mixed/ES/Restrict не реализованы. До передачи проверить реальный compiler/driver и минимальный reproducer, актуальное состояние существующих issues. UP-001–006 не закрыты.

---

**Предыдущие записи ниже — исторические; актуальная информация E008 выше.**

Создан: 2026-12-11. Назначение: собирать обнаруженные при работе над Legacy Edition вероятные общие дефекты и ограничения оригинального NVForever, независимо от экспериментов E001–E004. Целевой репозиторий для будущих сообщений: [LootJunkieAzza/NVForever Issues](https://github.com/LootJunkieAzza/NVForever/issues).

## Правила

- Идентификаторы UP-001, UP-002 и т. д. постоянны; не переиспользовать. Один независимый дефект — одна запись. Не смешивать проблему кодировки, шрифта, переводов или рендеринга без доказательства общей причины.
- Категория: вероятный upstream bug, подтверждённый upstream bug, ограничение/feature request, неизвестное происхождение, Legacy-only. Статус подачи отдельно: кандидат → проверка → готов к передаче → отправлен (номер и URL issue) → исправлен/закрыт/дубликат. Фиксировать версии и даты.
- При обнаружении симптома сравнить точную базу upstream с рабочей веткой. Неизменённый код — свидетельство вероятного upstream происхождения, но не доказательство воспроизводимости официального бинарника. Если возможно, подтвердить на актуальном официальном релизе/поддерживаемой системе; не заставлять владельца повторять отменённые Vulkan-тесты. Если проверка невозможна, явно указать это.
- До отправки искать существующие открытые и закрытые issues, проверить актуальную версию и исправления; избегать дублей. Если issue уже есть, записать ссылку. Не утверждать, что поиск выполнен, если нет.
- Готовить англоязычное сообщение: версия/commit, OS/session/backend/GPU/driver, необходимые шаги, ожидаемое и фактическое поведение, минимальные очищенные логи, исходники/предложение исправления и ограничения доказательств. Не прикладывать игровые данные, сохранения, личные пути, полный сырой лог. Не путать оригинальный NVForever с Bethesda Fallout: New Vegas.
- Публиковать issues или комментарии upstream только по отдельному поручению владельца; пока только реестр в форке. По возможности передавать полезные исправления после отдельного согласования. Локальное исправление не означает, что upstream исправлен.
- Специфические ошибки аппаратного GLES/Haswell (EGL/display handle/present modes) пока остаются в EXPERIMENTS.md, не добавлять в upstream очередь автоматически. При новых доказательствах происхождение пересмотреть.

## Сводка

| ID | Краткое описание | Категория | Статус передачи |
|---|---|---|---|
| UP-001 | Автоопределение Windows-1251 и mojibake русских игровых текстов | Вероятный upstream bug | Кандидат, не отправлен |
| UP-002 | '?' в названиях языков при выборе языка | Вероятный upstream bug | Кандидат, не отправлен |
| UP-003 | Ненативное полноэкранное разрешение при одном video mode Wayland | Ограничение upstream / feature request | Кандидат, не отправлен |
| UP-004 | Вероятно устаревший R32Float blit warm для CPU-расчёта ряби | Вероятная избыточная работа / совместимость | Кандидат, не отправлен |
| UP-005 | PCSS/ALCS mixed sampler conflict on Naga GLSL | Legacy GL, кандидат upstream | Кандидат, не отправлен |
| UP-006 | GLES HAL D2Array target heuristic | Legacy GL, кандидат upstream | Кандидат, не отправлен |

## Общая доказательная база

[код] База upstream v0.9.1: `558acf9faadf0f5871709b6a565160ca96e4a5bc`. E003 собран из этого же SHA с дополнительным Cargo feature wgpu/gles, без Rust-патчей; Vulkan-путь работал аппаратно (неудовлетворительная скорость). E004 `ca83e9e7857460abae63100ce49e00910ece94b8` отличается только четырьмя Rust-файлами (main.rs — добавление display bridge, bevy_render/lib.rs, renderer/mod.rs, settings.rs). [Сравнение](https://github.com/Avukatum/NVForever/compare/558acf9faadf0f5871709b6a565160ca96e4a5bc...ca83e9e7857460abae63100ce49e00910ece94b8). Симптомы зафиксированы до E004; его патч не является причиной. Официальный бинарник без дополнительной GLES feature отдельно по этим симптомам не проверен. Не считать текущий upstream затронутым без проверки. Поиск существующих issues и актуального релиза отложен до подготовки публикации.

[наблюдение] E003, 2026-12-11: Ubuntu 26.10, GNOME/Wayland, Intel Iris Pro P5200 (Haswell GT3), Mesa 26.2.4-1ubuntu1, аппаратный Vulkan с noncompliant opt-in. E003 logs/наблюдения в [EXPERIMENTS.md](EXPERIMENTS.md). Владелец отменил повторные Vulkan-тесты; не возвращаться к ним ради реестра.

## UP-001 — Russian game text may be decoded with the wrong code page

- Категория: вероятный upstream bug. Статус: кандидат. Upstream issue: не создан.
- [наблюдение] E003: русские DLC-сообщения в логе имеют mojibake, меню и настройки на английском. Точный выбранный CP на старте и состав локализованных плагинов не подтверждены.
- Ожидается: корректная кириллица игровых текстов из русской установки; автоматический выбор ru для интерфейса, если язык игры достоверно определён и пользователь не выбрал иной.
- [код] [setup.rs:101–168](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvforever/src/setup.rs#L101-L168), [main.rs:1649–1656](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvforever/src/main.rs#L1649-L1656), [text_guess.rs](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/crates/fnv-esm/src/text_guess.rs), [ru.toml](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/lang/ru.toml). Автоэвристика читает FULL/NAM1 до 64 KiB на плагин, пропускает compressed records, сравнивает количество high bytes; default CP1252. [гипотеза] CP1251 мог не пройти эвристику, в частности при смешанном load order; не доказано.
- [план] После чистого E004 GL теста при необходимости сравнить автоматический выбор и штатный NVF_CODE_PAGE=1251 в отдельном профиле, проверить лог старта и игровые тексты. Явная кодировка — диагностический обход, не окончательное исправление. Английский игровой контент не переводится ru.toml. Проверить на официальной версии при доступной возможности.
- Минимальный сценарий для будущего issue (пока не подтверждён stock): локализованная русская игра, чистый профиль, без явной code page, открыть меню/новую игру и проверить DLC/диалоги; приложить очищенный startup log и сравнение с явным 1251.
- Связь с Legacy: обязательная задача следующей функциональной версии, см. TECHNICAL.md.

## UP-002 — Language picker displays question marks for unsupported glyphs

- Категория: вероятный upstream bug. Статус: кандидат. Upstream issue: не создан.
- [наблюдение] E003: меню/настройки английские, при выборе языков часть названий отображается вопросительными знаками, русский не удалось нормально выбрать. Точный режим шрифта и перечень затронутых имён не зафиксированы.
- Ожидается: все доступные языки в списке различимы и выбираемы, независимо от текущего locale и кодировки растрового шрифта.
- [код] [language.rs:35–56](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvf-play/src/language.rs#L35-L56), [pause.rs:1335–1366](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvf-play/src/pause.rs#L1335-L1366), [lang/README.md](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/lang/README.md). Русский TOML уже поставляется; Sharp покрывает Latin/Cyrillic, а автоматический выбор Sharp ориентируется на имя текущего языка. [гипотеза] В списке выбора не применяется подходящий fallback для всех имён; проверить путь отрисовки. Не считать это доказанным отсутствием шрифта или перевода. Для CJK нужны соответствующие глифы отдельно.
- [план] Проверить список Display → Interface → Language на Raster и Sharp при English/ru, загрузку lang, кириллицу и сохранение language=ru; зафиксировать ожидаемое/фактическое и скриншот без приватных данных. Проверить stock при возможности. Сценарий не требует новых Vulkan-экспериментов.
- Связь с Legacy: обязательная локализация; UP-001 и UP-002 не объединять до доказательства общей причины.

## UP-003 — Lower fullscreen render resolutions unavailable on Wayland

- Категория: ограничение upstream / feature request (не утверждать нарушение обещанной поддержки; композитор может предоставлять только нативный физический режим). Статус: кандидат. Upstream issue: не создан.
- [наблюдение] E003: при Full screen меню предлагает только 2880x1800, лог монитора сообщает один video mode. Оконный режим 1280x800 доступен. Симптом возник на GNOME/Wayland до E004.
- Ожидаемое улучшение: выбирать ненативное внутреннее разрешение (например 1280x800) в полноэкранном режиме без необходимости физически переключать режим монитора. Surface остаётся нативной, 3D render target реально уменьшается, UI/мышь и пропорции корректны.
- [код] [window_mode.rs:89–99](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvforever/src/window_mode.rs#L89-L99), [window_mode.rs:168–224](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvforever/src/window_mode.rs#L168-L224): варианты берутся из video modes и выбранного размера, а INI хранит отдельные window/fullscreen значения. [upscaler.rs](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvforever/src/upscaler.rs) содержит Off/FSR/DLSS/SGSR2; возможность текущих альтернатив проверять отдельно.
- [план] Проверить актуальный upstream и существующий render scale, если есть. Предложить независимое внутреннее разрешение/лёгкое масштабирование без обязательных compute/upscaler backend, сохранив режимы Windows и Vulkan. Не выдавать добавление пункта в меню за реальное снижение нагрузки. При будущем тесте проверить лог surface и render target, переключение режимов, сохранение выбора, мышь/UI.
- Связь с Legacy: обязательная задача следующей функциональной версии; отдельный патч после изолированной проверки E004.

## UP-004 — Review stale R32Float blit warm keys and validate format capabilities

- Категория: вероятная избыточная работа при запуске / потенциальный дефект совместимости. Статус: кандидат, не отправлен; upstream issue не создан. Дата: 2026-12-11.
- [код] В базе v0.9.1 `558acf9faadf0f5871709b6a565160ca96e4a5bc` [blit_warm.rs](https://github.com/Avukatum/NVForever/blob/558acf9faadf0f5871709b6a565160ca96e4a5bc/engine/nvforever/src/blit_warm.rs) включает R32Float в список предварительно компилируемых blit-конвейеров с/без alpha blending и объясняет его рябью. В E004 [ripples.rs:395–417](https://github.com/Avukatum/NVForever/blob/ca83e9e7857460abae63100ce49e00910ece94b8/engine/nvforever/src/ripples.rs#L395-L417) рассчитывает высоты на CPU и загружает их через RenderQueue::write_texture; [water.rs:168–170](https://github.com/Avukatum/NVForever/blob/ca83e9e7857460abae63100ce49e00910ece94b8/engine/nvforever/src/water.rs#L168-L170) использует нефильтруемую float texture, [water.wesl:111–119](https://github.com/Avukatum/NVForever/blob/ca83e9e7857460abae63100ce49e00910ece94b8/engine/nvforever/src/water.wesl#L111-L119) читает её через textureLoad и интерполирует вручную. Рябь не нуждается в рисовании в R32Float как color attachment ни на Vulkan, ни на GL.
- [наблюдение] E004 GL (Intel Haswell, Mesa 26.2.4, Wayland): `Device::create_render_pipeline, label = 'blit pipeline': Format R32Float is not renderable`. Это отдельная validation error, не доказанная причина фатального вылета SSAO. На Vulkan лишняя компиляция вероятна по коду, но её стоимость не измерена; официальный релиз на GL не проверен.
- [гипотеза] Список warm может содержать устаревшие ключи после перехода ряби на CPU. История перехода и отсутствие иных реальных потребителей R32Float render attachment ещё не проверены. Не утверждать, что формат вообще не используется или что удаление улучшит FPS.
- [предложение] Проверить все фактические render targets; если R32Float не нужен, удалить только устаревшие warm keys и обновить комментарий. Независимо от этого фильтровать warm keys по фактическим возможностям адаптера и включённым features устройства: RENDER_ATTACHMENT, BLENDABLE при blending. Сохранить sampled R32Float и рябь.
- [код] Локальный E005 [GL-002](https://github.com/Avukatum/NVForever/commit/1422853d6760c205b12b0bd8a2814e01f8a69864): capability filter только на GL, Vulkan без изменения; не удаляет R32Float. CI запущен по сообщению владельца, результат и hardware validation ещё не подтверждены. После успешного теста проверить воду, актуальный upstream и дубликаты; затем подготовить англоязычный issue с разделением доказанных фактов и гипотез. Не повторять отменённый Vulkan FPS-тест. Ожидаемая выгода — меньше ненужной работы при старте и меньше ошибок совместимости, не обещание роста игрового FPS.

## Шаблон следующей записи

### UP-NNN — English issue title

- Категория; статус передачи; номер/URL upstream issue (или не создан).
- Версия upstream, SHA форка, дата, среда, backend, исходное наблюдение.
- Шаги воспроизведения; ожидаемое/фактическое.
- [код] Ссылки; [наблюдение] очищенное доказательство; [гипотеза] отдельно.
- Проверка stock/latest и поиск дублей: что выполнено/нет.
- [план] Следующий шаг; связь с задачами Legacy; статус локального/upstream исправления.

## Уточнение после E004 (2026-12-11)

- UP-001/UP-002: E004 raw archive включает lang; явные NVF_CODE_PAGE=1251 и NVF_LANG_DIR подтверждают ru в startup log и чтение русской строки settings. Автоопределение без override, список языков, визуальные глифы, игровой текст и сохранение выбора ещё не проверены; кандидаты не закрывать. UP-003 без изменений.
- E004 выявил два GL-дефекта: стандартный Bevy SSAO shader translation и R32Float blit warm. Ведутся как GL-001/GL-002 в TECHNICAL.md, пока не UP-NNN: штатный upstream бинарник на GL не проверен, точное происхождение SSAO translation требует проверки Naga/wgpu. После исследования проверить существующие issues в соответствующих upstream (NVForever, Bevy, wgpu/Naga); не публиковать без отдельного поручения. Сохранить возможность восстановления эффектов.

## E005 — уточнение GL-001/GL-002 (2026-12-11)

[код] Naga v30.0.1 GLSL writer подтверждает ограничение depth textureLoad и ошибочный путь raw depth gather; временный GL-only guard стандартного SSAO. Warm R32Float исправлен capability filter; рябь текущего движка sampled CPU-upload, не камера. См. TECHNICAL.md, source `ca6089c7be7cd72b38e49e718ce340f310b88395`. UP-001/002/003 открыты; новых upstream issues не публиковали. После hardware validation исследовать Naga/wgpu issues и возможное исправление GLSL, не считать временный guard финальным.

## E005 — уточнение реестра (2026-12-11)

[наблюдение] UP-001/002: CP1251/ru подтверждены; settings layout предупреждает об обрезанном русском label и 19 notes over budget. Main menu log entries английские, визуальный перевод/глифы не проверены, автоматический выбор/сохранение языка не проверены. Не закрывать UP-001/002. UP-003 без изменений. UP-004: GL-002 skip R32Float подтверждён; вода ещё не проверена, кандидат не закрыт.

[наблюдение] GL-003..006 в TECHNICAL.md: bloom format, fragment binding limit, CubeArray heuristic, Naga depth textureLoad в imagespace_blur_pipeline. Пока Legacy-only/происхождение требует проверки; не регистрировать как подтверждённые upstream bugs. В будущем сравнить точные исходники и версии Bevy/wgpu/Naga, искать дубликаты; для GLSL depth textureLoad возможен кандидат в wgpu/Naga. Не публиковать upstream issues без поручения, не добавлять сырой лог.


## E006 — уточнение кандидатов (2026-12-11)

[наблюдение] GLX hardware P5200 даёт 32 fragment texture image units и 160 combined; в E005 vendored wgpu-hal gles жёстко ограничивал 16, E006 query+capacity patch. Это кандидат на изучение upstream wgpu GL limits, не подтверждённый универсальный upstream bug; EGL/CI pending. GL-003 format, GL-005 cube heuristic, GL-006 raw depth GLSL имеют отдельные локальные адаптации (TECHNICAL.md); перед любым upstream issue проверить версии и дубликаты. Никаких новых issues не публиковали. UP-001..004 открыты, русский/кириллица и fullscreen не закрыты.

## E007 — два кандидата совместимости upstream (не отправлены)

| ID | Компонент | Статус |
|---|---|---|
| UP-005 | Naga GLSL combined sampler conflict for depth images in PCSS / ALCS | Кандидат, только Legacy GL воспроизведение; не отправлен |
| UP-006 | GLES HAL D2Array inferred as D2/Cube from layer count | Кандидат, только Legacy GL воспроизведение; не отправлен |

### UP-005 — PCSS shader uses the same depth image with multiple samplers on GL
[наблюдение] E006 New Game FAIL на P5200, GL 4.6 Mesa 26.2.4, Naga 30.0.1: `Conflicting samplers for _group_0_binding_5_fs`, `A image was used with multiple samplers`, pbr_opaque_mesh_pipeline. [код] E006 mesh.rs и shadow_sampling.wesl побайтно совпадают с v0.9.1 base; PCSS defs не зависят от backend, shader sampling raw+compare. E007 [05167bf9a64c286147cbc734359e944e2430d293](https://github.com/Avukatum/NVForever/commit/05167bf9a64c286147cbc734359e944e2430d293) минимально обходит конфликт на Linux GL, но аппаратный тест ещё не выполнен. Возможный владелец исправления — Naga/wgpu/Bevy или адаптация NVForever. Не доказана воспроизводимость stock binary или текущего upstream; до передачи проверить текущую версию, дубликаты, минимальный shader reproducer и корректный combined sampler mapping. Не выдавать PCF fallback за полное upstream исправление.

### UP-006 — explicit D2Array view disagrees with GLES HAL inferred target
[наблюдение] E006 три D2 vs D2Array messages; их causal relationship с crash не доказана. [код] E007 [848125e3c5aa9a09ab5a43bad5f825f4a41dc5df](https://github.com/Avukatum/NVForever/commit/848125e3c5aa9a09ab5a43bad5f825f4a41dc5df): explicit D2Array dummy и directional/spot allocation используют padding, учитывают GL cube heuristic. HAL target inferred из layer count, view descriptor приходит позднее; GL-005 отдельно. Возможный upstream wgpu issue, известные ссылки в HAL #1614/#1574 требуют проверки; не заявлять дубликат или статус без проверки. Не доказана воспроизводимость stock binary/current upstream. UP-001–004 остаются открыты. Никаких upstream issues/комментариев не создано.

## E007 аппаратный результат (2026-12-12)

[наблюдение] UP-005/006: прежние ошибки не повторились в E007; PCSS fallback и padding не считать полноценным upstream исправлением. GL-009 raw-depth GLSL в alpha blend — родственный GL-006/001 кандидат Naga/wgpu, пока не отдельный подтверждённый upstream bug; soft_fade call graph и другие consumers требуют проверки. Не публиковать issues, UP-001–006 остаются открыты.
