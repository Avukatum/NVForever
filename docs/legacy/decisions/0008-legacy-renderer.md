# ADR-008 — самостоятельный Legacy Renderer

**Принято владельцем 2026-12-12; уточнено для Strict Vanilla E015 до первой сборки. Реализация начата, приёмка не завершена.** Область: NVForever Legacy Edition. Канонические статусы: [BACKLOG](../BACKLOG.md); этапы: [ROADMAP](../ROADMAP.md); ближайший шаг: [STATUS](../STATUS.md). Это стратегическое решение, не доказательство устройства оригинального движка и не утверждение о готовности нового рендерера.

## Контекст и альтернативы

[решение] Вместо бесконечного упрощения отдельных PBR-эффектов и вместо отдельного движка на другом API выбран самостоятельный специализированный графический путь внутри Rust/Bevy/wgpu. Существующий рендерер сохраняется как Modern; общие игровые системы не дублируются. Устранение текущей патологической стоимости — первый инкремент, а не повод объявить весь Legacy готовым. ADR-003/004/005/006/007 и существующие GL-обходы не отменяются; их пересматривают только с доказательствами. Ограничение прежней GOALS на переписывание рендерера уточнено: специализированный путь разрешён, переписывание всего движка не требуется.

## Требования владельца (разделы 1–19 стратегического решения)

## 1. Главная цель

Принято решение о разработке самостоятельного высокопроизводительного графического конвейера NVForever Legacy Renderer.

Основная цель — не просто обеспечить совместимость современного движка с устаревшими графическими процессорами, а создать графический конвейер, оптимизированный непосредственно под реальные графические потребности Fallout: New Vegas.

Необходимо стремиться к производительности, превышающей производительность оригинального Fallout: New Vegas на одинаковом оборудовании, при сопоставимых настройках и сохранении оригинального визуального качества.

Основной принцип:

**Не выполнять вычисления, которые не дают визуального или функционального преимущества относительно оригинальной игры.**

Упрощение алгоритмов приветствуется. Ухудшение оригинального визуального результата — нет.

Не воспринимать существующую архитектуру Bevy PBR как неизменную основу графического движка.

## 2. Архитектурное разделение

Предусмотреть три независимых уровня графических настроек:

### Graphics API
- OpenGL;
- Vulkan.

### Renderer
- Legacy;
- Modern.

### Graphics Quality
- Low;
- Medium;
- High;
- Ultra / Very High.

Legacy Renderer должен быть самостоятельным графическим конвейером, а не набором переключателей, отключающих отдельные эффекты современного рендерера.

При этом Legacy Renderer не должен быть искусственно ограничен OpenGL. По возможности его архитектура должна поддерживать как OpenGL, так и Vulkan.

Modern Renderer должен сохранять существующие графические возможности NVForever.

Legacy Renderer должен стать основным рекомендуемым режимом для NVForever Legacy Edition.

Переключение рендерера может первоначально требовать перезапуска приложения, если это существенно упрощает архитектуру и обеспечивает стабильность.

## 3. Целевая аппаратная конфигурация

Первоначальная аппаратная платформа:

- Intel Core i7-4770HQ;
- Intel Iris Pro P5200, Haswell GT3e;
- 128 МБ eDRAM;
- 16 ГБ оперативной памяти;
- Linux;
- Mesa;
- аппаратный OpenGL;
- 1280×800.

Архитектура не должна содержать необоснованной привязки исключительно к данному GPU.

Оптимизации должны быть применимы и к другим интегрированным и маломощным графическим процессорам.

## 4. Исходная проблема производительности

В E014 получены следующие показатели:

- оригинальный Fallout: New Vegas через WineD3D — ориентировочно 20–30 FPS;
- NVForever Legacy Edition — около 5–6 FPS;
- непрозрачный проход — приблизительно 25 мс;
- прозрачный проход — приблизительно 150 мс.

Два наиболее дорогих объекта:

- `meshes/effects/ambient/industrial/indfxlightraysleft01.nif`;
- `meshes/effects/ambient/industrial/indfxlightrays01.nif`.

Их условная суммарная стоимость составляет около 80% измеренного GPU-времени в наиболее медленной части теста.

Несмотря на приблизительность сравнения с оригинальной игрой, текущие результаты свидетельствуют о необходимости существенной оптимизации прозрачного графического конвейера.

## 5. Специализированные графические программы

В Legacy Renderer необходимо отказаться от универсальной обработки всех классов материалов посредством одного сложного PBR-пути, если такая обработка не требуется для получения соответствующего изображения.

Предусмотреть специализированные семейства материалов:

- Legacy Unlit Opaque;
- Legacy Unlit Additive;
- Legacy Unlit Alpha;
- Legacy Unlit Multiply;
- Legacy Lit Opaque;
- Legacy Lit Alpha Test;
- Legacy Lit Transparent;
- Legacy Terrain;
- Legacy Water;
- Legacy Environment;
- Legacy Character.

Начинать с реализации Legacy Unlit Additive.

Использовать максимально простые специализированные вершинные и фрагментные программы.

Не формировать полную структуру PbrInput для простых неосвещаемых материалов, если её данные не используются.

Исключать ненужные вычисления посредством специализации шейдеров на этапе компиляции, а не только посредством условных переходов во время исполнения.

Минимизировать количество:

- интерполируемых атрибутов;
- временных регистров;
- текстурных выборок;
- shader bindings;
- математических операций;
- условных переходов;
- операций чтения промежуточных буферов.

## 6. Световые лучи, частицы и прозрачная геометрия

Простые неосвещаемые эффекты должны использовать минимально необходимый графический путь.

Целевая организация вершинного шейдера:

- преобразование координат;
- преобразование текстурных координат;
- обработка цветов и прозрачности вершин;
- вычисление углового затухания;
- вычисление простого дистанционного тумана, если это допустимо.

Целевая организация фрагментного шейдера:

- выборка базовой текстуры;
- применение интерполированных цветов;
- применение прозрачности;
- применение затухания;
- вывод результата для аппаратного смешивания.

Перенести угловое затухание во вершинную стадию для подходящих материалов, если это обеспечивает требуемое визуальное соответствие.

Не выполнять попиксельную нормализацию векторов, вычисление углов и другие операции, если их можно вычислить на вершинах или заранее на CPU без существенной потери точности изображения.

Сохранять оригинальные параметры материалов и анимацию эффектов.

## 7. Мягкие пересечения прозрачной геометрии

Пересмотреть архитектуру `soft_fade`.

Текущая реализация использует:

- чтение глубины сцены;
- восстановление мировых координат;
- вычисление производных;
- векторные произведения;
- восстановление нормалей;
- вычисление углов между поверхностями;
- дополнительные математические операции.

Такой алгоритм не должен автоматически применяться ко всем подходящим прозрачным материалам Legacy Renderer.

[решение владельца, уточнение E015] Для обычного Legacy NoLighting transparent (Add/Blend/Premultiplied) целевой Strict Vanilla **не выполняет искусственное soft intersection и near-camera fade вообще**. Сохраняются авторское угловое затухание, texture/vertex alpha, аппаратный depth test и depth-write semantics, UV/animation/fog/colour/HDR/SDR. Никаких промежуточных Simple/Near-only режимов. Modern сохраняет Advanced; особые алгоритмы Legacy — только адресно при подтверждённой необходимости для оригинального эффекта. Отсутствие depth-based fade не доказывает отсутствия всех способов скрытия пересечений в оригинале. Публичные поведенческие источники и ограничения: [clean-room note](../../spec-notes/legacy-nolighting-fade.md). Общий depth prepass/layout и TransmissionAnchor остаются до аудита других потребителей.

## 8. Аппаратное смешивание цветов

Пересмотреть функции:

- `add_display`;
- `fogged_addition`;
- `ADD_LINEAR`;
- `TransmissionAnchor`;
- `view_transmission_texture`.

Текущий механизм аддитивного смешивания требует чтения изображения непрозрачной сцены и многократного преобразования цветового пространства для каждого фрагмента.

Цель — по возможности использовать аппаратные blend states вместо программной эмуляции смешивания.

Исследовать и реализовать подходящие варианты:

- SRC_ALPHA / ONE;
- ONE / ONE;
- SRC_ALPHA / INV_SRC_ALPHA;
- ZERO / SRC_COLOR;
- premultiplied alpha.

Организовать цветовой конвейер таким образом, чтобы необходимая семантика смешивания обеспечивалась форматом буфера и графическим состоянием, а не чтением предыдущего изображения для каждого фрагмента.

Для SDR Legacy Renderer рассмотреть отдельный конвейер на основе подходящего UNORM render target.

Правильно учитывать:

- цветовое пространство текстур;
- цветовое пространство render target;
- линейное освещение;
- кодирование цвета;
- HDR;
- SDR;
- последовательное смешивание нескольких прозрачных поверхностей;
- порядок ImageSpace-постобработки.

Не допускать неправильного двойного преобразования sRGB.

При устранении зависимости аддитивных материалов от копии непрозрачной сцены исключить принудительный `TransmissionAnchor` для представлений, которым такое копирование не требуется.

Копировать изображение только тогда, когда это действительно необходимо для воды, преломления или других активных эффектов.

## 9. Упрощение освещения

Для Legacy Renderer разработать специализированную модель освещения, ориентированную на воспроизведение оригинальной графики, а не на физически корректную симуляцию света современного уровня.

Поддерживать:

- ambient lighting;
- diffuse lighting;
- specular lighting;
- normal maps;
- emissive;
- локальные источники;
- направленные источники;
- environment mapping;
- параметры освещения игровых ячеек;
- параметры погоды.

Не использовать сложную современную BRDF там, где необходимый визуальный результат может быть получен более простым способом.

Не выполнять дополнительные PBR-вычисления с последующей компенсацией их результата, если эквивалентное освещение можно вычислить непосредственно.

Рассмотреть:

- простые diffuse и specular модели;
- специализированные варианты по количеству источников света;
- предварительное вычисление постоянных параметров на CPU;
- обработку части освещения на вершинах для подходящих материалов;
- исключение расчётов неактивных источников;
- упрощённые cubemap-отражения.

Не заменять без проверки освещение всех материалов одной универсальной упрощённой формулой.

## 10. Туман

Использовать максимально простые специализированные алгоритмы дистанционного тумана, соответствующие параметрам оригинальных игровых ячеек и погоды.

Для аддитивных материалов применять прямое ослабление добавляемого света коэффициентом пропускания тумана, если это математически и визуально корректно.

По возможности исключить повторный вызов общей постобработки для цвета объекта и чёрного цвета.

Переносить вычисления тумана во вершинную стадию для подходящей геометрии, если интерполяция не создаёт заметных артефактов.

## 11. Буфер глубины

Разграничить следующие механизмы:

- аппаратный depth test;
- запись глубины;
- предварительный проход глубины;
- текстура глубины, доступная шейдерам.

Не выполнять полный предварительный проход всей непрозрачной геометрии автоматически, если его наличие не требуется или не даёт выигрыша производительности.

Рассмотреть:

- совместную запись цвета и глубины;
- повторное использование сформированного depth buffer;
- условный depth prepass;
- выборочный depth prepass;
- получение читаемой глубины только для активных эффектов.

Не нарушать reverse-Z, first-person depth, декали, воду и ImageSpace-эффекты.

Предварительный проход должен сохраняться там, где он действительно уменьшает суммарную стоимость кадра.

## 12. Тени и отражения

Legacy Renderer должен воспроизводить тени и отражения оригинальной игры, а не обязательно все современные способы их формирования.

Сохранять:

- оригинальные запечённые тени;
- тени персонажей в соответствующих режимах;
- оригинальные environment maps;
- необходимые отражения воды;
- оригинальные настройки дальности и качества.

Дополнительные каскадные тени всей сцены, современные контактные тени и другие улучшенные механизмы должны быть необязательными.

Не выполнять повторный рендеринг мира отражающей камерой, если отражающая поверхность отсутствует в видимой области либо эффект может быть корректно воспроизведён более простым способом.

## 13. Современные графические технологии

В стандартном Legacy Renderer не должны автоматически использоваться современные технологии, не требующиеся для воспроизведения оригинального визуального результата:

- физически корректное PBR-освещение;
- SSAO / GTAO;
- SSGI;
- RTGI;
- современные screen-space reflections;
- современные объёмные облака;
- современные объёмные световые среды;
- subsurface scattering;
- дополнительные облачные тени;
- дополнительные тени ландшафта;
- современные алгоритмы смешивания ландшафта;
- расширенные процедурные атмосферные эффекты;
- обязательный TAA;
- обязательный temporal upscaling.

Не путать современные графические технологии с оригинальными эффектами, имеющими похожие названия.

Оригинальные световые лучи, туман, дым, частицы, normal maps, отражения, HDR, bloom и другие эффекты должны сохраняться при соответствующих настройках.

Учитывать, что многие современные технологии уже отключены в Vanilla. Само их повторное отключение не является оптимизацией.

## 14. HDR и ImageSpace

Не считать современный тонемаппер обязательным компонентом Legacy Renderer.

Разработать более простой путь SDR и соответствующий путь HDR, ориентированные на оригинальный визуальный результат.

Сохранять функциональность:

- Depth of Field;
- Bloom;
- HDR;
- ImageSpace Modifiers;
- эффектов VATS;
- размытия;
- эффектов получения повреждений;
- визуальных эффектов препаратов;
- переходов между игровыми состояниями;
- Pip-Boy;
- игровых и скриптовых эффектов.

Не выполнять постэффекты, которые неактивны в текущем кадре.

По возможности объединять совместимые полноэкранные операции и сокращать копирование промежуточных изображений.

## 15. Организация геометрии

Использовать современные возможности аппаратного обеспечения там, где они позволяют ускорить воспроизведение оригинальной графики.

Приоритетные направления:

- frustum culling;
- отсечение невидимых ячеек и помещений;
- консервативное occlusion culling;
- корректное использование оригинального LOD;
- batching;
- instancing;
- группировка непрозрачных материалов;
- сортировка непрозрачной геометрии для уменьшения overdraw;
- кеширование графических состояний;
- сокращение переключений shader programs;
- сокращение загрузок текстур и буферов;
- повторное использование GPU-ресурсов;
- сокращение CPU/GPU synchronization.

Не нарушать порядок прозрачного смешивания и оригинальную семантику материалов.

Не сокращать дальность видимости и детализацию ниже соответствующего оригинального пресета ради формального увеличения FPS.

## 16. Использование существующей архитектуры

Сохранять:

- Rust;
- Bevy;
- wgpu;
- ECS;
- управление ресурсами;
- загрузку игровых файлов;
- физику;
- анимацию;
- игровые механики;
- интерфейс;
- существующую поддержку модификаций.

Legacy Renderer первоначально следует реализовывать как специализированный графический путь внутри существующей архитектуры.

При необходимости допускается создание собственных материалов, shader pipelines, render phases и render nodes.

Допускаются существенные изменения графической архитектуры, но не необоснованное переписывание всего движка.

Избегать дублирования общей игровой логики между Legacy и Modern.

## 17. Порядок реализации

### Этап 1 — Legacy Unlit Additive

Создать специализированный облегчённый путь для неосвещаемых аддитивных материалов.

В первую очередь устранить потенциально избыточные вычисления, обнаруженные на двух проблемных световых лучах E014.

Использовать существующие результаты профилирования.

Проверить независимо:

- сложный soft fade;
- фрагментный angle falloff;
- общий PBR material path;
- программную эмуляцию смешивания;
- повторную обработку тумана;
- чтение глубины;
- чтение копии изображения.

Не требовать отдельной полной сборки для каждого небольшого диагностического варианта, если их можно безопасно объединить в одной экспериментальной версии.

### Этап 2 — Остальные Legacy Unlit материалы

Распространить специализированную архитектуру на дым, частицы, свечение, вспышки и другие прозрачные эффекты.

### Этап 3 — Legacy Color Pipeline

Оптимизировать аппаратное смешивание, форматы буферов, цветовые преобразования и промежуточные изображения.

### Этап 4 — Legacy Depth Pipeline

Устранить необязательные проходы глубины и зависимость от дополнительных depth textures.

### Этап 5 — Legacy Lighting

Разработать облегчённую модель освещения непрозрачных и освещаемых материалов.

### Этап 6 — Legacy World Rendering

Оптимизировать ландшафт, воду, тени, отражения, LOD, batching и видимость.

### Этап 7 — Интеграция Legacy Renderer

Добавить переключатель графического конвейера в настройки.

Обеспечить независимость Renderer, Graphics API и Graphics Quality.

До завершения реализации не обозначать частично реализованный графический путь как полностью готовый Legacy Renderer.

### Этап 8 — Финальная оптимизация

Провести профилирование полного графического конвейера.

Устранить диагностические накладные расходы.

Проверить CPU, GPU, потребление памяти, стабильность и энергопотребление.

## 18. Критерии успешности

Эталоном визуального соответствия является оригинальный Fallout: New Vegas, а не существующий Modern Renderer NVForever.

Legacy Renderer не обязан воспроизводить современные графические улучшения Modern Renderer.

Он обязан воспроизводить оригинальное визуальное качество при соответствующих настройках.

Целевые показатели:

- первичная цель — устранение патологической стоимости прозрачной геометрии;
- промежуточная цель — достижение производительности оригинальной игры;
- основная цель — превышение производительности оригинальной игры на одинаковом оборудовании;
- ориентир — стабильные 30 FPS;
- дальнейший ориентир — 45 FPS;
- перспективный ориентир — 60 FPS и выше.

Указанные показатели являются инженерными целями, а не гарантированными результатами.

Принимать оптимизацию только после проверки:

- визуального соответствия;
- производительности;
- стабильности;
- отсутствия существенных регрессий игровой функциональности.

Использовать контролируемое сравнение оригинального Fallout: New Vegas и NVForever при одинаковых разрешении, сцене, положении камеры и сопоставимых графических настройках.

В первую очередь сравнивать время кадра в миллисекундах, а не только средний FPS.

## 19. Требования к независимости разработки

Сохранять действующие требования clean-room.

Не использовать декомпилированный, дизассемблированный или утёкший программный код оригинального движка.

Технические решения разрабатывать самостоятельно на основании:

- собственных исходников NVForever;
- общедоступных графических алгоритмов;
- документации графических API;
- математических принципов;
- разрешённых данных игровых ресурсов;
- наблюдаемого поведения оригинальной игры;
- аппаратного профилирования.

Не считать предложенный алгоритм доказанной реализацией оригинального движка без допустимого подтверждения.

Не подменять доказательства предположениями.

## 20. Сопоставление с текущей архитектурой

[код] Точная ревизия `f49f33819c0976f8e86dda597f45dc6161c9c5ad`, ветка legacy-opengl:
- `engine/nvf-assets/src/nif_material.rs` L1012–1092: NifSurface — MaterialExtension, использует общий nif_material.wesl; specialize добавляет NVF_SOFT_FADE, ADD_LINEAR, HDR и другие определения, NVF_LEGACY_FAST_FALLOFF — env-guard, не полноценное разделение рендереров.
- `engine/nvf-assets/src/nif_material.wesl` L428–445: soft_fade объединяет near-camera fade, глубину, world reconstruction и ориентацию поверхности; сохраняет исключения неба и почти параллельных поверхностей. На E015 владелец отдельно принял отказ и от soft intersection, и от искусственного near-camera fade; авторский angle falloff остаётся. Промежуточные варианты отменены до сборки.
- Там же L1198–1206: noncanonical falloff всё ещё выполняет нормализацию и dot во фрагменте. Перенос в вершины меняет интерполяцию, особенно на больших карточках: лишь кандидат. L1504–1534: повторная post-lighting обработка цвета и чёрного, затем display-add через pow и чтение opaque transmission либо ADD_LINEAR. Замена на linear blend в текущем target не гарантирует совпадение цвета. Даже при fixed-function blending в display/UNORM target необходим тест нескольких перекрывающихся поверхностей, clamping, гаммы, HDR/SDR и ImageSpace.
- `nif_material.rs` L1520–1556: TransmissionAnchor — невидимый вырожденный треугольник во всех слоях, принуждает копию непрозрачной сцены. Удалять только после проверки всех потребителей по каждому view (Modern, рефракция, вода, scope/minimap и смешанные материалы); никакого белого placeholder вместо необходимого изображения.
- `engine/nvforever/src/quality.rs`: уже существуют Look::Vanilla/Enhanced, маппинг оригинальных INI, Custom/Steam Deck. Renderer не является Look, API или Quality. Сохранить существующие настройки/переопределения и миграцию; отдельный переключатель не раньше достаточного покрытия, не отождествлять Modern с Enhanced. E015 целевой Legacy Edition launcher default Legacy; прямой engine default Modern, откат NVF_RENDERER=modern. Это выбор для аппаратного теста, не финальная приёмка. Поддержка GL/Vulkan — цель общей архитектуры, runtime Vulkan остаётся отдельной приёмкой REG-001.
- `engine/nvforever/src/imagespace.rs`: существующие ScreenModifiers, engine_dof, motion_blur, update_grade и tile_menu_blur связаны с симуляцией/камерами. Не обойти их ценой потери игрового эффекта. Разделить данные эффекта и графическую реализацию, сохранять порядок.

[наблюдение] [E014](../experiments/E014.md): 148.02–158.19 ms transparent, 24.36–25.03 ms opaque, 174.93–185.46 ms wall в поздних окнах; 5–6 FPS. Два hot draws: Add/unlit, depth_write=false, soft fade, authored angle falloff, без normal map/refract/decal. 88.63 и 59.42 ms в одном окне, n=5 на draw, но это отдельные условные средние, не парная сумма. Около 80% root time — ориентир, не доказанная экономия. 83% projected AABB второго объекта — не число закрашенных пикселей. CI и intro/house/exit PASS только для наблюдённого пути; полнота визуальной/игровой приёмки ещё нет. WineD3D 20–30 FPS — сообщение владельца, не контролируемый тест. Нельзя обещать достижение 30/45/60 FPS по вычитанию этих средних.

## 21. Техническое задание ближайшего этапа — E015 / LR-001 + PERF-004

[решение владельца 2026-12-12, корректировка до сборки] Предыдущий план causal A/B Simple/Near-only отменён. Реализовать один целевой Strict Vanilla путь, а не оптимизированную разновидность добавочных эффектов Modern. E014 baseline достаточен для первого сравнения. Clean-room: только публичная документация и наблюдения; не использовать исходники модов/декомпиляцию. См. [note](../../spec-notes/legacy-nolighting-fade.md).

1. У обычных unlit Add/Blend/Premultiplied NIF-материалов в Legacy полностью убрать искусственное soft intersection и near-camera fade на этапе shader specialization. Не читать depth для этого эффекта, не реконструировать scene/world normals, не выполнять screen derivatives, gap, coplanarity, near distance/thresholds/smoothstep. Не удалять world position/normal/distance, нужные angle, fog и прочим эффектам.
2. Actual base material key, не filename/FormID и не mesh blend key alone. Preserve hardware depth test/write, blend states, authored angle, texture/vertex opacity/colour/UV, animation, fog, HDR/SDR, sort order; no quality/API/view restriction merely for fade elimination. Modern unchanged; special transmission/refraction/terrain/Pip-Boy paths stay existing. Preserve global depth prepass/layout, anchor and other consumers, GL/Vulkan lowering and wgpu validation. Only two startup renderers, not separate fade settings; E015 launcher default Legacy, engine default Modern. Route logged and per-draw NVF_LEGACY_NO_FADE marker must be present for E014 rays, NVF_SOFT_FADE absent.
3. Rust classifier/key/fallback/state regression tests; actual NIF shader compile SPIR-V, isolated production soft-fade helper GLSL/SPIR-V verifies no depth/derivative/near operations in no-opt-in; full CI + package owner-triggered. No changes to parity goldens/tolerances. Record limits (representative non-bindless non-tonemapped fixture, no local compiler/GPU); shader bindings only removed where no active consumer; shared Bevy layout retained.
4. One E015 hardware run after CI/package. Same 1280×800 Vanilla Low ru on P5200 GL; intro/house/warmup, comparable camera ~30–60s, FPS/wall/root/opaque/transparent and both identified draws with shader defs and n/coverage. Check rays, wall/floor crossings, near-camera, overlapping effects, fog/brightness, localization, exit. Full unique log next to binary. No compulsory Modern rerun or intermediate variant; fallback only as needed for diagnosis. Original parity not Modern pixel equality; if specific visual deficit vs original confirmed, implement narrow material-specific behavior later. Further hardware/Vulkan/visual acceptance remains open. E014 two hot means not exact simultaneous sum; no FPS guarantees.
5. Subsequent priorities explicitly in BACKLOG: vertex angle, dedicated Unlit Additive pipeline, remove PBR, hardware blending, avoid transmission read, anchor removal where safe, fog optimization, conditional depth passes. Do not mix into E015. Keep PERF-008 cleanup and all existing obligations. This source is only first Legacy increment; LR-001 not DONE.

## 22. Последствия и критерии пересмотра

Собственные render phases/nodes и shader pipelines допустимы только там, где простая специализация не достигает требований. Риски: двойная обработка/рисование одной геометрии, несовпадающий depth/цвет, лишние copies, shader variant explosion, дублирование Modern и Legacy, GPU fallback, несовместимость модов. При неполном покрытии использовать явный временный fallback, учитывать его в измерениях, не объявлять Legacy готовым. Изменять архитектурный подход при измеренном отсутствии выигрыша или невозможности parity, а не при одиночном результате. Сохранять независимые GL/Vulkan и существующие GL-restore, LOC/DISP/PLAY/REG задачи. Финальный gate PERF-008/BUILD-001: убрать временную диагностику физически, сохранив штатные проверки, доступную историю и подтверждённые оптимизации. Clean-room/LEGAL/CLAUDE/AGENTS имеют приоритет, только разрешённые источники.

**Главный принцип: максимальная производительность при сохранении оригинального визуального качества.**

## 23. E016 — Static Unlit

[решение владельца 2026-12-13] По решению владельца 2026-12-13 приоритет Legacy — производительность; современные аппаратные возможности использовать для ускорения оригинального визуального результата, а не для повышения качества сверх FNV. Дополнительные Modern-only алгоритмы исключать из Legacy после проверки их назначения; упрощать сложные реализации до эквивалента оригинала. Не требовать равенства Modern, но не удалять оригинальные эффекты, материалы, механику или поддержку GL/Vulkan. Modern сохраняется.

[код] E015 `c7f9bc23e3ee6609c91fd9e422c1cf29249bfda6`: NIF fragment and vendored pbr_fragment hold runtime unlit branches although actual StandardMaterial key already guarantees unlit. The branches may still enlarge compiled shader/register pressure/resource use on old GL; the gain is a hypothesis, not proof that lit operations actually execute. E016 `0baeadc68d2eb79d4a593e0fb990a5579a7fdc69`: specialize ordinary Legacy no-fade materials using NVF_LEGACY_STATIC_UNLIT, strip lit input and lighting branches during WESL composition, share unchanged unlit colour expression with general path. Leave base texture sampling, UV transform/mip bias, parallax, material flags, alpha, authored falloff, emissive, fog, add_display, HDR/SDR, depth state and order unchanged. Special character/first-person/decal/debug/terrain blend paths retain general lighting. No new diagnostics; existing shader-def report used. This is a specialized shader variant, not a fully separate binding layout or new render phase.

[решение инженерное] Do not move normalized angle falloff to vertices yet: nonlinearity/interpolation across large light-ray cards can change the original appearance; assess safe geometry/error bound separately. Do not equate hardware linear addition with original display-value addition; add_display and transmission copy remain pending LR-003. No new dependencies/lock/workflow/cache modifications. Full CI, package, hardware and original parity required; no claimed FPS gain before test. Rollback source to E015 or revert E016 commit, retain Modern selector. See [E016](../experiments/E016.md).

## 24. Визуальная эквивалентность и приоритет профилирования

[решение владельца 2026-12-13, дополнение к постоянным принципам] Эталон Legacy — визуальный результат оригинального Fallout: New Vegas, не его внутренние алгоритмы. Использовать современные аппаратные и программные возможности везде, где они ускоряют эквивалентный результат; из нескольких эквивалентных способов выбирать наиболее производительный по измерениям. Не оптимизировать дополнительные эффекты, отсутствующие в оригинале и не нужные для его воспроизведения: исключать их из Legacy, сохраняя Modern. Предпочитать аппаратные операции программной эмуляции, специализированные шейдеры универсальным, предварительные вычисления повторным, вершинные вычисления фрагментным там, где это не ухудшает изображение. Приоритеты определять фактическим профилированием и суммарным временем кадра, а не только сложностью алгоритмов. Конечная цель — превзойти оригинал на одинаковом оборудовании при сопоставимом визуальном качестве.

После получения и анализа аппаратного результата E016 приоритетно рассмотреть LR-003: hardware additive blending, устранение попиксельного чтения копии непрозрачной сцены (view_transmission_texture) и избыточных цветовых преобразований. Порядок реализации уточнить по измерениям. Не считать линейное аппаратное сложение автоматически эквивалентным смешиванию в display values: проверять gamma/SDR/HDR, формат цели, насыщение, alpha, порядок и fog. Удалять копию/TransmissionAnchor только после аудита всех активных потребителей; воду, рефракцию, Modern и оригинальные эффекты сохранить. E016 не изменять до получения результатов аппаратного тестирования.

[критерии] Для сравнения вариантов учитывать фактическое GPU/CPU wall time, устойчивые окна и сопоставимые ракурсы/покрытие, стоимость всего конвейера (включая conversions/copies/pass transitions), стабильность и оригинальную визуальную/функциональную parity. Не принимать экономию в одном проходе за ускорение всего кадра, если другие проходы становятся дороже. Не вводить обязательную имитацию архитектуры 2010 года. Не объявлять исходный алгоритм известным без допустимых доказательств; clean-room и ранее согласованные GL/Vulkan, Modern, PERF-008 и другие обязательства остаются. Этот раздел уточняет порядок работ после §23 и исторического §21; BACKLOG — канонический реестр.

## 25. E017 — узкое преобразование additive и сохранение эквивалентности

[решение] Existing hardware premultiplied blend with zero output alpha is already additive. Nonzero add_display computes linear delta for display-space sum; direct ADD_LINEAR is not equivalent (0.25 + 0.25 → 0.5 vs ≈0.343 after linear blend/gamma). A gamma-encoded intermediate target would affect all blending/order/format/tonemap/ImageSpace; no such redesign without whole-pipeline measurements and original parity evidence. REFRACT is another active transmission consumer; retain anchor/copy. E017 `91c12f98cf8e3532369829bd1edffe62ffb92426` replaces two fog evaluations by analytical transmission only for ordinary static unlit additive with no nonlinear shader tonemap (fog(C)-fog(0)=C*T), skips scene sample and display powers only for zero contribution. Retain normal display sum, HDR/SDR fallback, Modern, authored effects. Float/GPU efficacy and visual parity require tests. Next prioritize actual frame cost, especially opaque LR-005, rather than blanket cuts. [E017](../experiments/E017.md).


## 26. E018 — новое ТЗ владельца: самостоятельный Legacy Renderer
[решение владельца 2026-12-13, новое ТЗ E018; имеет приоритет над прежним порядком LR и ограничением архитектурных изменений] Legacy — самостоятельный высокопроизводительный графический конвейер, не оптимизированный Modern/PBR. Разрешены собственные shaders, pipelines, phases/nodes, layouts, облегчённые структуры/буферы материалов, организация света, цветовые targets и аппаратное смешивание, подготовка/cache ресурсов. Rust/Bevy/wgpu/ECS, игровая архитектура, Modern, GL/Vulkan и clean-room сохраняются. Агрессивно исключать Modern-only улучшения, заменять сложные алгоритмы, переносить вычисления на CPU/вершины и удалять passes/copies там, где сохранён оригинальный результат. Отсутствие доказательства эффекта не доказывает его отсутствия: разрешённые документы, данные и наблюдения оригинала. Не требовать равенства Modern, не снижать оригинальные настройки/разрешение/дальность/текстуры/детализацию, не вводить произвольный cap источников. Перед оптимизацией проверить реальные shader defs, активные branches и форматы целевой конфигурации (E017 TONEMAP_IN_SHADER исключил оптимизацию горячего тумана). Приоритет: (1) LR-005 самостоятельный ambient/diffuse/classic specular/normal/emissive/environment, свет ячеек/погоды, audit clustered vs compact object/group lists с учётом CPU/GPU, draw calls и variants; (2) LR-001/002/005 отдельные Lit Opaque/Alpha Test и Unlit Additive/Alpha/Multiply, минимальные vertex/interpolants/layouts/bindings/ALU/samples; (3) LR-003 отдельный SDR target/blend, add_display/fogged_addition/transmission/anchor/tonemap, сохранять HDR/ImageSpace/порядок/цвет; LR-004/006 по фактической цене. Исследовать vertex falloff/fog/light по подходящим классам геометрии, не откладывать из-за одной теоретической ошибки интерполяции. PERF-009: bounded real prewarm/prefetch during intro if possible, cache FaceGen/partial update, keep old coherent model until new ready, не считать визуальную маску устранением фриза; не рисовать постоянно скрытый мир и не портить плавность видео. Объединять несколько обоснованных патчей в одной E, отдельные обратимые коммиты и проверки/изоляция без множества постоянных режимов. Расширить hardware acceptance после дома: Goodsprings/world, interiors, Strip, lights, combat, water/reflections, smoke/particles, Pip-Boy, HDR/ImageSpace. Инженерные цели GPU opaque 8–12ms, transparent 2–4ms, other 2–3ms, total 12–19ms, 60 FPS desired not promised; original Wine ~50 FPS room/~20 doctor dip informal, not controlled benchmark. Track CPU, 1% lows, p95/p99, cold hitches and stability. Самостоятельно принимать обратимые решения, не требовать согласования каждого; не подменять реализацию планами. См. ADR-008 §26.

[код] E018 LR-005: existing display diffuse is already independent from Bevy highlight; repo docs/spec-notes/nif.md records normal alpha, Specular flag and gloss exponent as observed inputs, original model remains hypothesis. nif_spawn::gloss_roughness maps n to r=(2/(n+2))^0.25. Existing GGX/Smith/Fresnel/multiscatter/area computation repeated despite display diffuse zeroed. New classical direct highlight function (63969250): use recovered n, F0/normal/material mask, Blinn half-vector, simple peak normalization and existing color conversion; punctual world point/spot and directional without advanced flags, area/other view fallback. Nonzero original highlights not proven equivalent; validate on representative specular surfaces before acceptance. Zero-weight optimization kept, negative held-light weights and independent transmission retained. New family still shares PBR input, clustered loops, view layout, ambient/env/shadow/post; not fully independent. Next separate ambient/diffuse/specular route and minimize bindings/inputs, evaluate CPU lists vs clustered with actual scene light counts and draw batching. Do not remove ambient/environment/normal/emissive by guess. E018 candidate 98fea73c5bf614b065961b19f3aa83252310de0b; both A/B switches independent; actual selection and execution to verify in hardware.
[уточнение E018] fcca7abb/98fea73c: retain textured point/directional and atmospheric directional fallback, use capability-independent plain lights guard, require actual zero diffuse term, share existing display clip constants with real shader fixture. Tests include TONEMAP_IN_SHADER + TONEMAP_METHOD_TONY_MC_MAPFACE production clip. This establishes intended test configuration, not measured execution or parity. No arbitrary light count cap.

## 27. E019 — самостоятельный Legacy Lit Shader

[решение владельца 2026-12-13, E019] Самостоятельный Legacy Lit Shader для обычных opaque/alpha-tested: ambient specular не вычислять там, где он затем вычитается; общие direction/distance/attenuation для diffuse+specular; исследовать прямой glossiness/normalization/pretransformed light, минимальный Lit input и постепенное исключение StandardMaterial/PbrInput. Проверять реальные shader defs, результирующий код и охват; normal/emissive/original environment/fog/alpha и специальные fallback сохранять. Не ограничиваться компенсацией PBR; отдельные обратимые коммиты в одной E. Clean-room, Modern, GL/Vulkan неизменны.

[решение] LR-003 отдельное исследование цветового конвейера и hardware blending; PERF-009 actual pipeline prewarm/cache/partial FaceGen, не увеличивать маску. PLAY-002/003 сохраняются. Проверить реальные активные пути E018 до выбора следующего изменения; не создавать отдельную сборку только для промежуточного патча.

[код / решение] E019 first source increment: `4e8123ceab2077f56e6c737f72ac9f2b4e648a3d`, [E019](../experiments/E019.md), [clean-room note](../../spec-notes/legacy-lit.md). Introduce compact direct-light math module rather than extend BRDF; pair-valued contribution for ordinary point/spot/directional lights, one preparation of gloss and normalization per fragment. Compile out ambient specular where it was canceled; preserve residual diffuse scale/bias (zero diffuse input does not imply zero bias), NIF environment map and material effects. Ordinary material classification excludes actual authored overlay/advanced/special routes rather than global IBL switch. Keep existing light traversal, shadow rules, PBR input/bindings and fallback until a justified minimal fragment/layout is ready; this is not full standalone renderer. No new runtime mode or intermediate package. Static anchor check PASS; CI, actual shader composition and hardware UNTESTED. Do not infer visual equivalence to original from E018 candidate equations. LR-003 and PERF-009/PLAY-002/003 remain active.

[код] ac4d1726abaf272e740406cbb07ce3829a232ca2: direct original gloss and CPU lobe normalization. NIF spawn and script material mirror preserve source exponent and reference roughness; GPU soft.yzw carries these values only under Legacy, soft.x and 176-byte ABI unchanged; a missing/changed effective roughness retains the previous inverse calculation. Temporary conditional PbrInput bridge only in ordinary Legacy. Modern output, authored overlays, special materials and exceptional light fallback retain their path. Added CPU reference/packing test; not run. Direct light colour conversion and full material ABI separation remain open. No new switch or diagnostic.

[код] 91bca84eafece82fed2935f1b37a22c902c0826e: actual StandardMaterial key NVF_LEGACY_LIT_OPAQUE for Legacy lit opaque/mask/alpha-to-coverage, dielectric without ORM, transmission, clearcoat or anisotropy; candidate consumed by NifSurface, special/authored/debug/prepass paths retain old defs. Mixed terrain NifSurfaceBlend calls the ordinary specialize method before setting its blend defs; explicitly discard its candidate first, preserving IBL/metal rather than accidentally selecting ordinary. No new user mode. Added selector regression tests; not run.

### §27 — E019 hardware outcome / next decision

[наблюдение / гипотеза] L213 fused source installed; L428–429 both zero-light and CLASSIC_LIGHT selected, actual fragment defs include normal map, DEPTH_PREPASS, TONEMAP_IN_SHADER + TONY_MC_MAPFACE, IRRADIANCE_VOLUMES_ARE_USABLE, VIEW_TRANSMISSION_TEXTURE, no storage-binding GE_3/6 in printed variant. E018 classic marker absent. Selection/installation proven, per-draw and per-light branch coverage not. E019 adapter still carries full LightingInput and compact LitInput, dynamic per-light fallback to shared PBR/display functions, pair returns, comparisons, per-light RGB pow(2.2), half-vector pow, duplicate distance checks before and within pair; possible Haswell register pressure/spills, divergent branches, expanded GLSL, or changed specialization/early-depth behavior; none proven by timings. Inspect actual uniform-buffer GLSL and compare compiled variants, count relevant draws, verify effective roughness fast branch and light eligibility; prioritize removing shared/fallback math from ordinary variant at specialization boundary, CPU-pretransform light color where equivalent, avoid simply adding another wrapper.

[решение анализа] E020 READY for source work, NOT dispatch-ready. E019 performance result rejected as default optimization; E018 is last faster measured reference (not full acceptance). Preserve E019 commits and corrected material eligibility; next source work first isolate/rework regression, use reversible existing NVF_LEGACY_CLASSIC_LIGHT=0 as control if needed (same E019 binary; no mandatory repeat or intermediate build now), not blanket reset of independent renderer goal. Prefer compile-time independent ordinary lit path, no per-fragment generic fallback where material/light classification allows; compare actual GLSL and whole-frame measured cost; preserve original normal/emission/env/fog and Modern/GL/Vulkan. Keep LR-003, PERF-009 real prewarm, PLAY-002/003 independent open; investigate prewarm for exact reflectron/creator variants and actual visibility. One coherent E020 candidate; no source changes or dispatch in this review per owner intent.

## §28. E020 — measured rollback and bounded prewarm (2026-12-13)

E019 hardware performance FAIL, opaque 35.03–37.53ms vs E018 25.03–25.49ms, transparent nearly unchanged. Do not assume a hybrid that retains generic PBR per-light fallback is an independent cheaper Lit path. Keep experimental code for optional A/B, opt-in NVF_LEGACY_CLASSIC_LIGHT=1 only; default source no fused injection. Preserve E019 FaceGen cache, static specializations and zero-light gate. A recovery in E020 remains a hypothesis, not proof of cause. Next independent ordinary Lit specialization must remove generic PBR work at the specialization boundary and validate actual emitted variants, visual parity, GL and Vulkan. No new approximation to original shading.

Resource prewarm uses actual winning ANIO/IDLE KF and cache key qualified by source, existing bounded worker pool and asset stores. Only real rigid mesh/material pairs with actual gameplay view key are sent to the same main-pass specializer/cache; no hidden scene, draw, forced GPU sync or arbitrary animation hold. Bounded 8 pairs/32 keys; GL camera may be inactive in intro, so CPU preload can precede GPU queue. No creator/prepass/shadow claim. Modern does not register the render prewarm. Intro UI bridge is separate from the renderer, noninteractive, release based on actual opening modifier/grade and a fresh pipeline gate sample; 8s safety cap only for failure/unusual starts. The gate is not proof of screen presentation. Validate original opening timing and mirror visibility before closing tasks. See [E020](../experiments/E020.md).

## §29. E020 — обязательное самостоятельное освещение (уточнение владельца)

[решение владельца 2026-12-13] E020 SOURCE READY отменён. НЕ запускать сборку. E020 должен включать самостоятельный специализированный Legacy Lit для ordinary opaque/alpha-test по умолчанию, без полного LightingInput/PBR fallback в горячем fragment; прежний путь — только резерв/контроль того же бинарника. Цель существенно превзойти E018, не только восстановить. Выбор shader family при material/pipeline specialization; минимальные необходимые ambient/diffuse/classic specular/normal/emissive/environment/fog, исходные параметры и CPU-константы, устранить компенсируемые вычисления, повторные light/color/distance операции, audit bindings/interpolants/GL uniform+Vulkan storage, compact light lists vs clustered без произвольного cap. LR-001/003: продолжить standalone unlit, hardware blends/scene reads/colour/fog/targets только при оригинальной эквивалентности, preserve water/refraction/HDR/ImageSpace. Сохранить prewarm/intro/FaceGen E020, продолжать реальные причины hitch. Один консолидированный E020, обратимые коммиты, реальные definitions/WESL/emitted code GL/Vulkan автоматизированные проверки до передачи, hardware отдельно. Никакой промежуточной сборки ради E018. Rust/Bevy/wgpu/ECS/Modern/GL/Vulkan/clean-room сохраняются.

### §29a. Реализация E020 и границы текущего checkpoint

Source HEAD 15300f782fdeafca5c3bc3db4c0cf551b505c83f; commit history and checks in [E020](../experiments/E020.md). Independent ordinary Lit kernel and compact resolved surface selected before fragment by actual material/view/light family. Default eligible Legacy; NVF_LEGACY_CLASSIC_LIGHT=0 control, never E019 hybrid. Reuse shared original NIF sampling/normal/env/fog/shadows and existing GPU layout until safe replacement; no per-light fallback. Preserve signed diffuse shadow contribution, original production attenuation, actual gloss and emission. No claim of visual parity or FPS. GL local light UBO 80*204=16320 bytes; naive 96-byte expansion violates 16KiB without reducing count. Compact light lists/CPU colours require safe capacity and binding design; don't reduce original light count. Zero additive avoids two postprocess calls and scene read, nonzero display addition unchanged because linear blend not equivalent. WESL/GLSL/SPIR-V actual compile gate pending; user prohibits dispatch. SOURCE IN_PROGRESS.

[решение владельца — аудит E020] Аудит владельца E020: не допускать смены shader family всего вида из-за обычных свойств света; CPU pretransform RGB/exposure, no-spec по реальному material key, компактные GPU bindings без снижения лимитов, SDR display blending с проверкой gamma 2.2 и actual destination vs snapshot; производственные counts/reasons/defs/timing/respecialization через PERF-008; сохранить prewarm/intro/FaceGen. Один E020, без промежуточного dispatch, standalone default / NVF_LEGACY_CLASSIC_LIGHT=0 контроль. Проверить реальные uniform GL/storage Vulkan и E019 definitions; не объявлять parity/compile без измерений.

### §29b. Hardware display target and audit follow-up (2026-12-13)

[решение владельца 2026-12-13] Высокий приоритет LR-003 внутри E020: не сохранять дорогостоящий software blending только потому, что линейное смешивание отличается от display-space. Реализовать аппаратный additive/alpha/multiply в подходящем display target, исключить opaque snapshot read и три pow из add_display на новом пути, соблюдать исходный sort, ADD_DISPLAY_MAX, precision, HDR/refraction/water/ImageSpace. Gamma 2.2 != sRGB; исходная гипотеза NVForever о цвете оригинала не эталон. Старый алгоритм — временный контроль того же бинарника; не запускать отдельные сборки.

[код / решение] Source `4363a926c8cb518f9f86542b251db5fd9192643e`: see [E020](../experiments/E020.md) for all eight commits and evidence. Keep independent ordinary Lit, remove whole-view fallback from radius/projected lights; CPU view/RGB factors and no-spec compile-time selection. GL extra RGB uses available per-view uniform, not extra clustered-light bytes; Vulkan optional separate storage. Preserve count 204 and shared shadow/cluster indices. Exceptional rect/advanced views still reference.

Choose bounded-by-existing-sort display runs instead of changing the whole framebuffer format: reusable Rgba16Float stores gamma-2.2 encoded values, actual destination encoded at entry, blend hardware, decode to original SDR target at exit. Add ONE/ONE with positive contributions; separate from alpha/multiply so SDR clamp precedes subsequent nonadditive draws. Ordinary alpha/multiply candidate equations not proven original. Do not equate old add_display opaque snapshot approximation with original. No global anchor/scene-copy removal until consumers eliminated; HDR/MSAA/OIT/special/unsupported/cold fallback. Two conversion passes per eligible run may erase gains; assess total including conversion and actual coverage. NVF_LEGACY_HW_BLEND=0 reference, NVF_LEGACY_CLASSIC_LIGHT=0 independent reference, same binary. No dispatch. New tests and static math PASS only, actual compile/hardware pending. Keep PERF-009 and further safe ABI minimization open.

### §29c. E020 compilation gate follow-up

[код / CI 2026-12-13] E020 attempt 2 [run 49063125093](https://github.com/Avukatum/NVForever/actions/runs/49063125093), job 150919152328, workflow 8371647827bea1f818f5ab7d9186908df359c930, resolved source c52314b821be17a1e412383951c17d6c93b6ddfb: shader gate PASS (raw depth 4/4; production Legacy fixture 1/1 including GLSL/SPIR-V; prior invariant error resolved), standalone aggregation/window/language tests 7/4/1 PASS, launcher and feature graph checks PASS. Release Rust build FAILED exit 101 in bevy_core_pipeline, legacy_display_blend.rs: E0521 line 28 ShaderDefVal::from requires static string; E0716 line 184 pass_span borrowed temporary Option. Corrective source `ffad9b36138b968d5102c7c4beda9daa79e2abe1`: restrict has() argument to &'static str (all callers use literals), bind run_diagnostics before pass_span so it lives through span.end. Diff readback PASS; no change to rendering equations, feature selection, diagnostic limit, sort, depth, target, fallback or Lit/CPU-light/prewarm/FaceGen. **E020 corrective retry pending; release compile and hardware UNTESTED on new SHA.** Other downstream compilation errors not ruled out; no package from failed attempt. Retry manual legacy-build.yml on main, experiment E020, source_sha exact corrective SHA, use_cache=true, use_compiler_cache=true, keep_debug_info=true. Connector has no workflow dispatch; owner starts a new run, not Re-run failed jobs. LR-003/LR-005 and PERF-009 remain open; previous architectural directives retained.

### §29d. E020 render system visibility correction

[код / CI 2026-12-13] E020 attempt 3 [run 49063855376](https://github.com/Avukatum/NVForever/actions/runs/49063855376), source ffad9b36138b968d5102c7c4beda9daa79e2abe1: shader gate PASS; previous E0521/E0716 absent; release FAILED on private DisplayBlendCache type in Core3d and OIT system scheduling. Fix `10087449d3de670c479036ba32739e6995da1bde`: public opaque cache type, private fields, explicit re-export for Local parameter, no render behavior changes. New CI/hardware UNTESTED; further errors possible. Retry main/E020/exact corrective SHA, use_cache/use_compiler_cache/keep_debug_info=true. See [E020](../experiments/E020.md).

### §30. E020 hardware outcome and E021 priorities

[наблюдение 2026-12-13] E020 hardware PARTIAL PASS, 1760-line owner log, manifest f46de80c85556752bfcc737eeae1a50755deeb25, checksums OK (L1–14), P5200 GL 4.6 Mesa 26.2.4, Vanilla Low 1280×800 ru, exit 0 L1758, no ERROR/panic. CI package PASS 49066139233. L434 actual NVF_LEGACY_WORLD_LIT + NVF_LEGACY_CPU_LIGHT_RGB selected, no per-draw coverage counts (not all draws proven). Heavy dialogue L1119–1180 GPU wall 41.24–46.61ms, opaque 8.93–9.96ms, transparent 29.80–34.21ms, 20–23FPS L1115–1169; later L1184/1203 wall 49.73/59.11ms, opaque 12.91/18.26, transparent 33.33/36.15, FPS 16/12. Compared E018 opaque 25.03–25.49ms, E019 35.03–37.53ms; large indicative gain, not matched views/A/B. E019 transparent 17.68–18.91ms; E020 heavy transparency regression, ~72–74% GPU wall. L1503–1582 later wall 14.99–19.68ms, opaque 5.05–6.65, transparent 6.59–12.83; L1480–1573 FPS 44–60, not stable 60; L1597 31FPS, L1614 35FPS. Vsync on L147, GL surface supports only Fifo L299, repeated 16.7ms; no uncapped maximum proven. L134 GPU usage unavailable, timestamps available. No original parity or general superiority claim.

LR-003: actual hardware blend run spans L882 onward; alternate Add/Alpha/Multiply pipelines compiled L863–871, but count per mode and actual hot-draw coverage unknown. NVF_PLAY_TEST_PIPELINE_LOG not evidenced; source legacy_display_blend.rs gates sampled batch/run counts on it. L1154–1203 first bounded nested hardware/reference spans ~0.02–0.03ms vs parent ~34–36ms, matched_parent/partition/coverage unavailable: cannot attribute remainder to conversions or late draws; total includes conversion. Hypothesis frequent encode/decode and target transitions, not proven. Preserve hardware blend and independent Lit; E021 prioritize reducing full-screen conversions/switches (persistent display target across compatible runs; audit boundaries/reference/HDR/refraction/water/ImageSpace, no reorder), first recover aggregate per-mode conversion/draw coverage and actual eligible hot rays/signs; existing same-binary NVF_LEGACY_HW_BLEND=0 control optional if necessary; no compulsory extra test now. Do not equate program snapshot approximation with original. Keep no-spec/CPU-light and light capacity.

PERF-009/PLAY-003: owner confirms visible mirror again, partial visual PASS for this run, not universal; freeze remains. L1209–1215 mirror 3s idle, model prepared at attachment, six images 4.54MB upload 33.25ms. L1219–1225 main/prepass pipeline creation 134.9/1899.6/3222.7/1984.1ms, frame 4011.49ms vs E019 5840.36 (~31% reduction) and E018 4840.57 (~17%), additional 941.19ms L1228 incl late HW Add create. Queue/compose/create sums overlap; not exact causal duration. Strong cold pipeline/driver association, not texture-only. Prewarm completion/cache hit not evidenced: anim_objects.rs prewarm_reflectron can early-exit on menu/new_game/candidate/KF/rig and only submits rigid main keys, not prepass; material.rs uses actual extracted view, seen and bounded keys. Audit eligibility/registration/cache-key identity and stage readiness, add bounded outcome/reason if necessary under PERF-008; warm exact main + alpha-test prepass and creator variants before use without hidden continuous draws/forced sync/arbitrary delay, prevent late stalls and preserve quest clock. L1244–1280 creator opens; frames 945.80/1148.73/689.56/449.65ms; initial cover 4.412s pending=0 capped=false vs E019 3.063/E018 5.942; latency regression vs E019; one race rebuild 9.28ms L1285, no sex/other comparison; retain FaceGen cache, partial/coherent replacement open. L1571 later cold create 999.99ms/frame 1005.44ms; general pipeline readiness too. PLAY-002 intro skipped 2.7s L376; camera restored L386–387 at 04:42:57.450, ImageSpace modifiers L431 at 57.627 (~177ms gap); no owner visual confirmation of room flash or natural end, remain open. No source edits in analysis. Next E021 source work: measured transparent bottleneck + targeted real pipeline prewarm, preserve E020 baseline; full visual/exterior/GL/Vulkan acceptance pending.

### §31. E021. Смешивание в компактной цели SDR и подготовка материалов

[решение 2026-12-13] Проверить в [E021](../experiments/E021.md) единую гипотезу о стоимости границ между проходами и создания их вариантов. Опорная ревизия E020 `f46de80c85556752bfcc737eeae1a50755deeb25` остаётся в истории. Оставить самостоятельный Legacy Lit, CPU RGB, классический свет, исходные материалы и число источников. В E020 получено 8,93–9,96 мс opaque и 29,80–34,21 мс transparent. Измерения на Iris Pro 5200 проведены без точного совпадения камер. Первые восемь вложенных интервалов не объясняют остаток времени.

**Граница цвета.** При Legacy, SDR, полном виде, одном отсчёте и sRGB-цели перевести фон в Rgba8Unorm один раз перед максимальным непрерывным отрезком совместимых команд. Внутри идут Add, Alpha и Multiply в исходном порядке. UNORM ограничивает результат каждого сложения перед последующим ослаблением. Преобразования становятся первым полноэкранным треугольником уже нужного прохода с отключённой записью глубины. Конечный decode нужен и после последнего аппаратного отрезка. Отдельная переиспользуемая текстура исключает чтение текущего вложения. При 1280×800 один уровень занимает 3,90625 МиБ вместо 7,8125 МиБ у RGBA16Float, без учёта выравнивания драйвера. Это расчёт ёмкости, время и трафик требуют измерений.

**Отвергнутые варианты.** Прямая запись всех opaque в эту цель изменила бы линейные выборки для преломления, воды и ImageSpace, потребовала бы иной трактовки альфа-канала и задела бы UI. Отдельная запись лишь части opaque добавляет границы и усложняет сохранение глубины и порядка. Альтернативный линейный view одной sRGB-текстуры нельзя считать переносимым на используемый GLES-бэкенд wgpu. Нативное смешивание прямо в sRGB attachment wgpu обычно работает с линеаризованным назначением. Для обычного линейного UNORM8 оставлен путь FP16, чтобы не терять младшие уровни при повторной квантизации. HDR, MSAA, OIT, viewport, override и Modern идут штатно. Холодный или неизвестный вариант разрывает отрезок, рисуется исходным шейдером и сохраняет нужный снимок сцены.

**Доказательства и пределы.** [Microsoft D3D9 gamma](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/direct3d9/gamma.md), [POSTBLENDSRGBCONVERT](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/direct3d9/d3dpmisccaps.md) и [уравнение кадра](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/direct3d9/frame-buffer-alpha.md) различают состояния чтения, записи и момент преобразования. Для D3D9 sRGB-состояния по умолчанию выключены. [NiAlphaProperty](https://github.com/niftools/nifxml/blob/develop/nif.xml) задаёт коэффициенты, тест и флаг сортировки. Эти источники не доказывают настройки FNV для конкретного кадра. [Обзор NIF](../../spec-notes/nif.md) и [аудит](../../spec-notes/nif-engine-gap-audit.md) подтверждают распространённость SRC_ALPHA/INV_SRC_ALPHA, SRC_ALPHA/ONE, ONE/ONE и ZERO/SRC_COLOR. Выбор кусочной sRGB для SDR проверяет сохраняемость кодов исходной цели. Правильность цвета и точность наложений остаются гипотезами для аппаратного сравнения. Контроли в том же бинарнике приведены в [TECHNICAL](../TECHNICAL.md).

**Шейдеры.** Общий производитель вершин и раскладка bind groups сохранены. Отдельный вход LegacyCard выбирает только нужные интерполянты. Ветви без отверстий и угловой маски исключают чтение holes и расчёт falloff. Без текстуры не нужны её UV и выборка. Нормализация направления, модуль скалярного произведения, нелинейный falloff, расстояние и экспоненциальный туман не коммутируют с интерполяцией. Оставить их на фрагменте при необходимости. При добавлении света вычислять пропускание и единожды вклад рассеяния. Без тонального преобразования достаточно пропускания. Для нелинейной кривой сохранять разность двух результатов с тем же дизерингом. Multiply не нуждается в расчёте освещения или тональной кривой. Специальные материалы сохраняют прежние программы.

**Прогрев.** Использовать реальный ключ текущей камеры, раздельные ключи основного и предварительного проходов, фактические mesh layout и ключ материала. Регистрация альтернатив и преобразований общая с рендером. Прогрев ограничен по числу запросов, не требует фиктивных сущностей, отрисовки скрытой комнаты и ожидания GPU. Подготовка KF и NIF использует существующие фоновые задания. Прогрев GPU начинается при активной игровой камере. В редакторе сохранять руки для правок головы при неизменных входах первого лица. Замена дерева сущностей происходит после успешной подготовки на CPU. Доказательств готовности каждого GPU-ресурса в тот же кадр пока нет.

### §32. E021: аппаратный результат и следующий этап

[наблюдение 2026-12-13] E021 hardware PARTIAL PASS, owner log 4713 physical lines, source dfe13be5e9cdef9a52d903537ed850c55f2af5d0, CI 49132549479; executable/launcher checksums OK, hardware P5200 GL 4.6 Mesa 26.2.4, Vanilla Low 1280×800 ru, Vsync/Fifo only, exit 0 L4712, no ERROR/panic. First extended gameplay test through creator, Vigor Tester and Mojave exterior; visual parity/flash/mirror actual visibility not reported, natural intro end untested. Skip 2.6s L376; camera restored L387, modifiers L431 ~167ms later. No uncapped or matched-camera/Wine comparison.

**Interior**: L929–1028 early light view 60FPS, GPU wall 14–15ms; L1102–1234 dialogue 22–25FPS, L1176/1190/1215/1229 wall 38.68–41.61ms, opaque 9.66–11.44ms, transparent 26.25–27.55ms vs E020 41.24–46.61 / 8.93–9.96 / 29.80–34.21ms (indicative, not matched views). Later heavy L1251/1268 wall 49.31/58.68ms, opaque 16.13/20.83, transparent 29.20/32.39; FPS 18/15 L1250/1265. L1642–1805 39–60FPS, L1922–2967 after tester 36–60, many 46–53. L2759/2812/2844 wall 13.63–13.77ms, transparent 2.63–2.66ms, conversion 1.53–1.59ms. L1143–1267 ~242–243 Lit vs 13 reference commands (2 base, 11 surface/shader), ~95% of classified commands, not pixel/time coverage. Compact L1178 etc 65 batches, hw24 (7 Add/16 Alpha/1 Multiply), ref41, cold0, 40 conversions/switches, 41 passes, E020 planned 22 pairs (44 conversions) same order, not measured historical count. Full conversion sum unavailable in these windows: partial 4.21–4.44ms L1176–1229, not total; no extrapolation. Compact successful, but 40 transitions is excessive; audit reference reasons and equivalent blend eligibility, persistent target with safe boundaries, no sorting change. Do not blanket convert special/refraction/UI effects. Preserve Lit and original visual requirements.

**PERF-009/PLAY-003**: L131 prefetch start candidate=false; source anim_objects.rs prewarm_reflectron sets started once, combines unique ANIO lookup + winning IDLE record/fields MODL/KF validation into one Option; failure persists with no retry. Exact failing branch not known; split reason and resolve actual VAODocGiveReflectron idle 0010658C (L1273–1278) from loaded data, qualify KF by real idle source and allow bounded retries/legitimate duplicates without guessing mod choice. L1279 uploads 6 images/4.54MB 34.13ms, L1281 first mirror main 7 seen/0 match/0 ready, depth 3/0/0. L1286/1290 frames 400.52/1043.08ms vs E020 4011.49 max (74% lower), cold compose/driver creation still; not aggregate delay or causal prewarm win. L4710 Mesa disk shader cache hits342 misses165; cross-run cache confound. L1320 creator main 16/16/16, depth12/12/12, 17 prewarm IDs ready, cover 0.336s L1322 vs E020 4.412 (92.4% shorter); L1385 cumulative creator 79/79/79 and 55/55/55, positive evidence of exact reuse, no proof visual coherence for every race. Keep creator prewarm and partial rebuild, check remaining spikes. Mirror visual confirmation pending.

**New broader bottlenecks**: Vigor Tester L1806–1843 opens; L1836 7689.45ms frame, 11 pipeline creates overlapping sum 7336ms, upload 38.35ms L1820; subsequent 17–19FPS L1840–1890, wall52.62–57.15ms, opaque35.02–38.09ms. L1841 tester view 0 Lit/229 reference (223 view, 6 base), separate main view 82/5 L1842. Audit actual view feature gate/lighting, auxiliary camera scope and exact prewarm for tester/other known interfaces, preserve authored UI. Do not assume all opaque GPU time belongs to that camera. Exit house L2971–2973: transition to Mojave; L3404 2FPS and 6665.9ms low, L3497/3500 9672.02ms frame, render9650.5ms, main48.3ms, 37 pipeline creates overlapping sum12617ms, L3493 626 images/66.36MB prepared 990.01ms. Not solely shader or I/O. Outdoor L3643–4545 12–21FPS (19 periodic samples before final cell growth), 9 cells ~3856 refs/11–13 actors, later 12/4489/17, RAM3.4–3.5GB. L3641–4546 windows wall46.60–71.52ms, opaque16.17–23.50ms, transparent8.09–28.05ms, early prepass3.56–29.62ms; L4209/4460 prepass29.34/29.62ms dominant. Full conversion sums 0.57–4.04ms in outdoor windows, far less than total; L4067 hw7 of227 batches ref220; L3961 hw11/207 ref196; no cold in sampled stable frames. L3960 208 Lit/45 reference/46 other, L4303 170/35/81; identify terrain/foliage/other/reference with actual timed passes before changes. Prepass audit depth consumers and alpha-test/terrain/vegetation duplication, do not globally disable or reduce detail blindly. Outside main 18–44ms also warrants CPU profiling; CPU/GPU spans overlap. GPU usage unavailable, timestamps present with rejected samples excluded. L4702 scripts avg0.579ms across run, not proof no CPU bottleneck. Prioritize E022 measured exterior opaque/prepass/transparency, shared pipeline readiness at zone/UI transitions and mirror candidate fix; retain compact path/creator success, improve bounded accounting and reference coverage. No source changes in this review. No visual acceptance or general original superiority claim.

### §33. E022 — условия выбора глубины и света, подготовка по реальным ресурсам

[решение 2026-12-13] Состояние этапа A и ревизии в [журнале](../experiments/E022.md). Критерий выбора пути задаёт роль камеры и материал. API GL/Vulkan в выборе не участвует. Modern сохраняет общий путь.

| Вид или потребитель | Решение |
|---|---|
| Мир и основной вид игрока | Сохранить раннюю глубину и копию. Вода, декали, отдельные soft fade, ImageSpace и эффекты среды читают глубину в разных точках. Для SSAO, контактных теней и других ранних чтений нужна готовая текстура до окончания opaque. На Vanilla Low часть эффектов выключена, но это не доказывает отсутствие читателей во всех сценах. У сохранённых совпадающих проходов возможен Equal без записи. |
| Планарное отражение | Отдельная камера без воды, рук и слоя impact decals с MSAA Off. Роль LateReflection оставляет DepthPrepass как запрос текстуры и layout. Ключ ранней специализации удаляется, узел обходится, основной проход использует reverse-Z GreaterEqual с записью для непрозрачных и масок. Одна копия после opaque обслуживает позднее чтение перед transmission и прозрачностью. При добавлении раннего потребителя убрать роль. Проверить затраты overdraw и отражённые полупрозрачные эффекты. |
| Маски NIF | Только точный Mask на однообразцовой камере с одной глубиной. Сохраняются позиция, skin/morph, dither, UV transform, mip bias, alpha вершины, текстуры и оба порога. Убраны передача world_position и UV-B, ветви других режимов и выборка holes. Отдельно сохраняются holes, falloff, first-person, MSAA coverage, тени, normal/motion/deferred и рефракция. Обычная сплошная глубина без discard или fade уже обходится без fragment. |
| Другие виды | Камера оптики содержит воду и декали. Тени сохраняют свою проекцию и culling. Temporal/upscaler сохраняют normal/motion и предыдущие положения. Vigor и меню замка сохраняют собственную аппаратную глубину без запроса ранней копии. |

[код] Для совместимых folded terrain и травы используются общие Legacy punctual/directional loops. Сохранены смешивание слоёв, нормали, ветер, гарь, покрытие, коэффициенты света травы до насыщения. Specular удаляется только при нулевом множителе. Листья с crown shadow, кора, билборды, специальные материалы персонажей, небо, вода, объёмные эффекты, материалы с отдельной физической моделью и специальные варианты освещения сохраняют свои пути. Обычные NIF и поддерживаемые карты окружения используют прежнюю обработку поверхности. Правила LOD, расстояния, плотности, инстансинга и числа источников не менялись.

[код] LinearRig выбирается явно для двух камер с положительным ambient. У Vigor сохранены два точечных источника, тёплые цвета, дальность, затухание, изоляция слоя, MSAA 4× и Linear. Меню замка использует собственные направленные источники. Диффузная составляющая и цвет блика остаются линейными. Не применять преобразование display мира. Прямоугольные источники, SSR, атмосферные и несовместимые виды остаются на общем пути. Проверить яркость и блики по кадрам оригинала.

[код] Для обычных Lit Blend и Add требуется точный режим StandardMaterial, допустимый NIF и подходящий вид. При совместимой компактной цели RGBA8Unorm итог после освещения и тумана переводится в sRGB, затем применяются straight alpha либо ONE/ONE со взвешенным источником. Сохраняются порядок, насыщение UNORM, альфа назначения по исходной формуле и механизм максимальных непрерывных групп E021. Lit не использует LegacyCard. Для привязки 24 различаются гарантированно независимая straight alpha и Add, которому при холодной замене нужен снимок. Оставить снимок при неизвестном потребителе и реальной передаче цвета. Единую цель через произвольные линейные проходы пока не вводить из-за разных уравнений, HDR, воды, ImageSpace и UI. Экономию переключений измерять отдельно от количества совместимых batches.

[код] Зеркало ищется среди winning ANIO по VAODocGiveReflectron, связи с VCG01DocGiveMirror и имени модели. Совпадающие нормализованные пути одного idle допустимы, конфликт равных кандидатов отменяет предподготовку. При появлении игровой сессии проверяется действующий путь IDLE заново. По шесть попыток до и после появления сессии. Нет жёсткого FormID или вмешательства в выдачу предмета. Замена KF, зависящая от конкретного актёра при воспроизведении, может дать промах.

[код] Vigor получает те же индивидуальные копии материалов с оттенками, свечением и настройками тумана ещё на скрытых моделях штатной загрузки. Специализация использует контракт BGRA8 sRGB, Gaussian, MSAA4, Linear, dither и transmission. Сверять view_match. Для ячеек используется фактический ключ камеры мира и новые пары mesh/material, в том числе terrain, grass, leaf, bark и LOD. Дополнительная очередь отделена от прогрева редактора и зеркала. До двух новых ключей и одной попытки подготовки display за кадр, по 32 просмотра на очередь, до 16 повторов отсутствующих загрузок. Лимиты касаются только подсказок. Реальная отрисовка имеет приоритет. Существующие загрузочный экран, gate, дисковый список pipelines, Vulkan cache и кеш Mesa сохраняются. Нового скрытого рендеринга или ожидания GPU нет.

[гипотеза] Под экраном загрузки дробление внешних ячеек по мягкому бюджету 32 мс и приём подготовленных моделей по 12 мс уменьшают пики. Одна неделимая операция может выйти за бюджет. GPU upload под экраном остаётся без ограничения, чтобы не выпустить ячейку с отсутствующими мешами. Интерьеры по-прежнему создаются целиком. Это не гарантирует устранения задержки драйвера, а очередь не охватывает все комбинации skin history, модов и поздних замен материалов.

[CI 2026-12-13] Реализация §33 на `375273009318ce54d4d17cec936bf95f9504f6a9` прошла [сборку E022](https://github.com/Avukatum/NVForever/actions/runs/49167215804) без дополнительных изменений. Окончательный выбор режимов глубины и света зависит от сопоставимых аппаратных измерений и проверки изображения.

### §34. E023 — пересмотр §33 по фактическим читателям

[Решение 2026-12-14] [E023](../experiments/E023.md). Дублирование геометрии и выборки альфы на всей улице слишком дорого по замерам Depth. Сохраняем раннее отсечение скрытых поверхностей внутри помещений, где регресс заметен прежде всего в Opaque. Снаружи на основной камере и в планарном отражении выбираем один проход для перспективы 1× без ранних читателей. Выбор зависит от роли и извлечённого состояния вида на текущем кадре. HDR сам по себе меняет цвет, готовая глубина до Opaque ему не требуется. Modern, оптика, дополнительные камеры и теневые карты сохраняют свои пути.

| Потребитель | Порядок и условие |
|---|---|
| SSAO, контактные тени, экранное рассеяние кожи | AO в освещении запускается между Prepass и MainPass, контактные тени и SSS читают глубину в Opaque. При наличии этих функций сохраняем ранний путь, включая пользовательскую AO. Постобработка AO возможна позже, для этого режима также выбран консервативный путь. |
| Нормали, motion, deferred, история, GPU occlusion, временной сдвиг | Предыдущая или дополнительная текстура, пирамида или двухфазное отсечение требуют старого порядка. Также не переключаем MSAA, нестандартные проекции, viewport, уменьшенное разрешение, SSR, OIT, атмосферу и RTGI. |
| Непрозрачные и Mask, растительность, сплошные участки полупрозрачных моделей | В однопроходном режиме сначала Opaque, затем AlphaMask. Оба пишут GreaterEqual reverse-Z. Alpha test, отверстия, дезеринг, ветер, гарь и стык слоёв сохранены. Сплошной участок остаётся отдельной маской. Первый план пишет свою сжатую глубину, раннюю текстуру для этого не читает. В списках раннего прохода очищаются сохранённые при смене режима группы. |
| Декали, вода, рефракция и частицы | Снимок глубины после обеих фаз готов перед передачей цвета. Внешние декали с before_transmission попадают в начало Transmissive, актёрские в Transparent. Вода читает глубину за поверхностью, преломление и прозрачность следуют после снимка. soft_intersections назначается только неосвещённым Add/Blend/Premultiplied. Смешиваемые материалы не меняют глубину из-за нового ключа. |
| Fog, ImageSpace, среда | Обычный туман использует позицию в мире. Экранные эффекты с чтением глубины, затопление, лучи и размытие ImageSpace используют уже готовый снимок. |

DepthPrepass оставлен для выделения текстуры и layout. Рендер обновляет единый признак NvfLateDepth и ключ до специализации ранней фазы. Отсутствие её ключа исключает и спекулятивный прогрев этого прохода. Риск — рост overdraw и холодные ключи при смене сцены. Сравнивать полное GPU wall и худшие кадры, включая возврат в помещение. При регрессе однопроходного вида вернуть ранний путь основной камеры через NVF_LEGACY_DEPTH=e022.

#### Материалы и подготовка

[Решение] Сравнение семи пар профилей приведено в [журнале](../experiments/E023.md). Возвращаем прямой вызов shade_world. Вызов через shade_weighted и умножения на единицу не нужны обычной поверхности. У NIF отдельный ключ учитывает второй порог альфы. Только при нулевом дополнительном пороге, отсутствии отверстий и углового ослабления и отсутствии активного soft fade убирается код покрытия расширения. Основной порог Mask, MSAA coverage и дезеринг остаются. Вариант без discard допускает раннее отклонение невидимых фрагментов на драйвере, решение принимает GPU.

* Трава получает собственную выборку материала. Контракт load_model задаёт одну базовую текстуру либо однотонную замену, Mask, двустороннюю отрисовку, одну нормаль земли с обеих сторон, нулевой reflectance и отсутствие карты эмиссии. Вход освещения не несёт взгляд, блик и эмиссию. Сохраняются UV, mip bias, цвет вершин, высота, движение на ветру, порог, сглаживание, гарь и свет углей. Неизменные веса освещения вычисляются один раз на CPU в свободных компонентах uniform. Для стандартного SSAO и normal prepass действует общий путь.
* Нормали и ненулевой блик ландшафта сохраняются. Остаются сгибание и смешивание ландшафтных слоёв, нормали и все исходные выборки. В обеих семьях используются реальные кластерные источники, затухание, конусы, направленный свет, тени и ambient. Перенос всей этой суммы на вершины менял бы освещение у границ радиуса и тень между вершинами. Кроны, кора, билборды, группировка, инстансинг, дальность, LOD и плотность не меняются. Трава уже использует NotShadowCaster.
* Lit Add/Blend оставлены для совместимых материалов. Сгенерированная программа E022 оказалась компактнее контрольной. Цель SDR, формулы смешивания, насыщение, очередность и границы переходов E021 сохраняются. В резервном Add без встроенного тонального преобразования вычисляется пропускание тумана. Через нелинейную функцию сохраняются обе оценки. Холодная замена Add продолжает читать снимок. HDR, UI, вода и преломление не переводятся в компактную цель. Для объекта с нулевой альфой нет общего раннего discard, так как возможны запись глубины и полное сложение.
* Сохранены поиск ANIO/IDLE/KF и повторные попытки, реальные запросы конвейеров, частичные замены FaceGen, загрузка ячеек и подготовка Vigor. Новые меши регистрируются событием и разрешаются по итоговым материалам и слоям в PostUpdate. Списки содержат идентификаторы без сильных ссылок. Проверки первой специализации Vigor отделены от замка. Общий ключ освещения меню прежний. Издержки наблюдателя при массовом появлении мешей и длинные кадры требуют измерения.

### §35. E024 A — выбор по фактической работе кадра

2026-12-14. Решение для этапа B, код ещё на E023. В части основной камеры заменяет выбор по умолчанию из §34. В части порядка работ уточняет §§17, 26, 30–34. [Основания и проверяемые опыты](../experiments/E024.md), [оригинал и ограничения доказательств](../experiments/E024/original.md).

**Выбран вариант D.** На основе E023 вернуть проверенную раннюю политику главной камеры. Далее отделять Legacy по семействам реально исполняемых команд, начиная с раздельных LAND. Сохранить общую геометрию, ECS, подготовку и совместимую очередь. Убирать универсальные вычисления на границе семейства. Независимо измерять всю цепочку от подготовки до следующего кадра. Собственные буферы и фазы нужны только при доказанной стоимости общего контракта.

| Вариант | Потенциал и соответствие оригиналу | Объём, сложность и сопровождение | Риски, совместимость и проверяемость |
|---|---|---|---|
| A. Продолжить точечную оптимизацию общего Legacy Lit и цвета | Дешёвые локальные выигрыши при большом охвате. Быстро достигается предел, если дорогая геометрия идёт мимо этого пути. | Мало кода за итерацию, растёт число взаимозависимых условий. | Легко сохранить Modern и обе API. Малые изменения видимости или состава проходов затрудняют атрибуцию. Оставить для подтверждённых случаев. |
| B. Вернуть графическую часть E021, сохранив подготовку | Ближайший исторический ориентир выше E022/E023. Даже у E021 наружный GPU wall 46,60–71,52 мс. Визуальной приёмки всей версии нет. | Разделение прогрева и старых ключей, двух версий материалов, prepass и тестов требует ручной сверки. | Меняются сразу несколько причин. Возможны потеря совместимости ключей GL/Vulkan и риск для Modern в общих файлах. Вернуть адресно раннюю глубину главной камеры, без отката остальных механизмов. |
| C. Сразу заменить все layouts, списки света, phases, submission и targets | Большой теоретический резерв при дорогой подаче команд. Не доказано, что именно она ограничивает эти кадры. | Самая высокая цена реализации, тестов и поддержки параллельного графа. | Риск расхождения GL uniform/storage, Vulkan, скининга, отражений, меню и захватов. Придётся заново доказать показ и прогрев. Сохранить как направление для подтверждённых подсистем. |
| D. Поочерёдно заменить дорогие семейства при фиксированных контрактах соседей | Доступ к пропущенным поверхностям без изменения плотности, порядка и разрешения. Выигрыш ограничен долей их дорогой работы. | Умеренная цена. Один классификатор для выбора, контроля и проверки прогрева. Удалять временные развилки после решения. | Реально сравнить две реализации одного семейства в одном бинарнике. Общие структуры и Modern не менять без необходимости. Проверять обе API и отрицательные условия при каждом расширении. |

**Причины и уверенность**

1. Установлено по коду и тестам. Отдельная база земли и окрашенные слои исключены из специализированного света. Отсутствие bindless на текущем GLES оставляет этот вариант основным для ближнего LAND. Общая программа обрабатывает каждый затронутый слой повторно. В E021 так уже было. Это потенциально большой постоянный расход, не доказанная причина разницы версий.
2. Сильное основание для выбора политики. Ранняя глубина в E023 уменьшила измеряемую сумму Opaque + Depth. Поздняя запись допускает дорогую закраску перекрытий. Само число повторных фрагментов не измерено. Ранний проход тоже дорог из-за масок. Его отмена по стоимости одного вложенного интервала была недостаточно обоснована.
3. Установлено методологически. Изменения счётчиков, состава видов, прогрева и кадров сравнивались как равнозначные запуски. В E021 и E023 при равных параметрах обычного света исследованные программы идентичны. Общее замедление диалога нельзя объяснить наружным LAND. Нужны данные о выбранных ключах, видах, движении лица, свете, нагрузке измерителей и времени всего кадра.
4. Вероятно, часть длинных переходов связана с первой специализацией и загрузкой. Сохранить совпадение ID зеркала и редактора, частичную замену FaceGen, подготовку Vigor, событийную регистрацию мешей и очереди. Неполное покрытие новых ячеек остаётся. Повторные запросы старых мешей, подготовка CPU на GL, дополнительные шаги физики и работа драйвера требуют отдельной проверки.
5. Не подтверждены доминирование преобразований цвета, польза полного отказа от clustered lighting, ускорение от замены всей прозрачности аппаратным сложением или превосходство Vulkan на этой машине. Время операций внутри Transparent нельзя добавлять к родителю. Запретить незаметное снижение исходного качества и произвольный предел числа источников.

**Архитектурная граница.** Будущее семейство определяется назначением поверхности, допустимым видом, проходом, входами и реальными возможностями привязок. Временное решение на B — изолированный выбор программы фрагмента с теми же данными, геометрией и состояниями. Не вводить ещё один универсальный материал. Если измерения покажут издержки ресурсоёмкой общей раскладки, отдельно испытать минимальные параметры LAND и привязки только используемых текстур. Если доминирует повтор слоёв, отдельно проверять способ точного накопления с сохранением нелинейности света и порядка. Если дорога очередь GL, начинать с повторного использования подготовленных данных, а не с замены всего render graph. Не переносить сложность на CPU без учёта его бюджета.

## 36. E024 B — решение реализовано локально

[2026-12-14] Подтверждена осуществимость варианта §35. Для следующей экспериментальной поставки выбран L. Его контроль R оставляет те же раннюю глубину, материалы и число слоёв с прежним шейдером раздельной земли. Сравнение D/R изолирует позднюю глубину при соблюдении прежних ограничений. P/R оценивает нагрузку профильного режима. Все четыре варианта используют один бинарник, настройки сравнения читаются при запуске. Результат по производительности остаётся открытым.

**Условие выбора.** Только реальный кандидат освещаемого материала, отдельная земля в NIF, подходящий вид, SDR 1×, обычная привязка, корректный Lights и доступный при необходимости RGB. Для базы допускается непрозрачный проход, для слоя — прямое альфа-смешивание без записи глубины. Используется классический свет Legacy с прежними входами. Зафиксирован отказ от вырезания дополнительной проверки покрытия и от переноса этих слоёв в Compact. Это оставляет одну независимую переменную между R и L. Смена настроек или вида проходит через существующую специализацию, механизм прогрева остаётся общим. Существующий запасной вариант обязателен для неподдерживаемых сочетаний.

**Принятие.** В [журнале](../experiments/E024.md) записаны локальные проверки, в [методике](../TESTING.md#e024-парная-проверка-в-goodsprings) — пороги сравнения, в [реестре](../TECHNICAL.md#e024-b-изменения-и-реестр-perf-008) — отключение и удаление. Если в L нет команд нужного семейства, сначала определить причину резерва. При неподтверждённой пользе на сопоставимых повторах оставить R. Отдельно оценить дом и материалы персонажей. Пересмотр всей архитектуры без новых измерений не требуется.

## 37. Приоритеты после испытаний E024

[Решение 2026-12-15] Сохраняется подход §35 с последовательной проверкой отдельных семейств. [Наблюдения на P5200](../experiments/E024/hardware.md) уточняют порядок. Это направление будущей работы. Исходники E024 остаются на `94386db48`.

**Сначала восстановить условия ручного теста.** PLAY-004 вызван трассировкой конвейеров в команде запуска. Сохранить штатную автоматизацию. До подтверждения управления использовать подробные журналы только для локализации затрат в сценарных кадрах. Функциональную приёмку и воспроизводимый замер проводить по [исправленной методике](../TESTING.md#ручной-запуск-e024).

| Область | Основание | Решение и способ опровержения |
|---|---|---|
| Дом, LR-003/005 | В диалоге Transparent занимает 27,68 из 47,03 мс. В двух профилях повторяется дорогой материал окна. | Первый кандидат — освещение обычного прозрачного NIF с заранее умноженным на альфу цветом. Сравнить с текущим Linear при тех же целях и порядке. Если партия дешева в ручном профиле либо полный кадр не ускоряется, не расширять специализацию. |
| Дом, LR-003 | В характерном кадре 20 пар преобразований цвета. Таймер захватывает до семи. | Цену переходов проверять отдельным опытом. Контролировать всю фазу и число проходов. Не масштабировать частичную сумму. Смена формата и порядка материалов не обоснована. |
| Дом, LR-004/005 | У E021 стоимость Transparent близка, Opaque был дешевле. Глубина у E024 в выбранном диалоге занимает 1,20 мс. | Для поиска регресса разделить обычные NIF, материалы актёров, маски и дополнительные виды. Сравнивать время пар глубины и Opaque. Переключение глобальной глубины, удаление освещения и массовый откат к E021 не обоснованы. |
| Goodsprings, LR-004/006 | Один маршрут с лёгким журналом. Профили GPU закончились в доме. | Оставить раннюю глубину контроля и ограниченный эксперимент LAND. До расширения сравнить R и L, затем отдельно R и P. При отсутствии целевых команд сменить точку наблюдения. При ограничении на CPU перейти к проверке подготовки команд и загрузки. |

### Первый опыт для дома

1. **Подтвердить цель.** В ручном профиле сопоставить сцену с окном и ближайший воспроизводимый ракурс без него. Это проверка привязки затрат к видимости. Для сравнения двух реализаций ракурс должен быть строго одинаковым. Учитывать изменившиеся соседние партии и переключения. Собрать количество валидных замеров, время прохода и кадра. Проверить, остаётся ли сигнал с отключённой детализацией партий.
2. **Изолировать шейдер.** При подтверждении испытать только вычисление света для подходящего освещаемого `AlphaMode::Premultiplied` в Legacy SDR 1×. Выбирать по точному ключу базового материала и поверхности. Номер конвейера, имя модели и общий флаг `BLEND_PREMULTIPLIED_ALPHA` для выбора непригодны. Оставить контроль в том же бинарнике. Сохранить Linear, формат и цветовое пространство цели, `One / OneMinusSrcAlpha` для цвета и альфы, порядок, глубину, нормали, блик, отражение, туман, эмиссию и тональное преобразование. Для неизвестных вариантов, рефракции, воды, HDR, MSAA, специальных поверхностей и Modern сохранить действующий путь.
3. **Отделить стоимость переключений.** Если она существенна, рассмотреть расширение только математически совместимых смежных групп с прежним порядком. Уже сейчас Compact объединяет совместимые команды. Прямое смешивание в экранных значениях может изменить результат линейного смешивания. До допуска доказать эквивалентность на контрастных фонах, полупрозрачных краях, пересечениях, значениях альфы 0 и 1, при последовательных Add, Alpha и Multiply. Не подменять Premultiplied обычным Blend или Add.
4. **Измерить регресс Opaque отдельно.** В одинаковых видах и при той же ранней глубине получить раздельное время по семействам с ограниченным числом меток. Не оценивать долю времени числом команд. Если доминирует обычный Lit, проверить по одной гипотезе из [аудита света](../experiments/E024/light.md#приоритеты-после-изоляции-нагрузки), начиная с повторного чтения одной карты только при совпадении ресурса, UV, семплера и LOD. Если дорожают актёры или другой вид, перенести опыт на измеренный путь.

**Приёмка.** Приоритет имеет длительность целого кадра без тяжёлой трассировки. Для 30 FPS бюджет около 33,33 мс, для 60 FPS — 16,67 мс. На фоне 47,03 мс GPU даже устранение одной дорогой команды не обеспечивает цель. Для обычной игры проверять повторяемость и медленные кадры, для профиля — механизм выигрыша. Перед принятием нужны [условия сравнения](../TESTING.md#критерии-решения), проверка изображения по [контракту оригинала](../experiments/E024/original.md), реальных определений шейдеров, GLSL/SPIR-V и резервных путей GL/Vulkan. При изменении изображения, управления или замедлении откатывать только проверяемое изменение. Новую временную диагностику при появлении регистрировать по PERF-008.

## 38. Метод первой правки после E024

[Решение 2026-12-15] Владелец запросил конкретный способ реализации для отдельного чата. [ТЗ первой серии](../experiments/E025.md) и [методы последующих опытов](../experiments/E025/methods.md) конкретизируют §37. E025 — рабочее имя, исходники остаются на E024.

Выбрана **специализация освещения по точному типу материала в Linear**. Обычный освещаемый Premultiplied при соблюдении условий перейдёт на существующий `shade_world`. Дешёвый путь выбирается до рисования, сохраняет назначение цвета и порядок с соседними партиями. Включение только по явному переключателю позволяет использовать один бинарник для контроля и опыта. При отсутствии доказанного выигрыша сохраняется исходное поведение.

| Альтернатива | Решение |
|---|---|
| Выбирать все партии с `BLEND_PREMULTIPLIED_ALPHA` | Отклонена. Этот ключ общий у Add и Premultiplied. У них разные формулы композиции. |
| Выделить ещё один независимый бит в `StandardMaterialKey` | В базовой ревизии свободных битов нет. Использовать четвёртое значение двухбитного поля Lit с проверкой всех читателей и сохранением старых значений. |
| Сразу перевести стекло на Compact | Отклонена. Изменятся и цветовое пространство смешивания, и границы переходов. Для первого опыта сохранить Linear и операции отражения NIF. |
| Ограничить область конверсии между сериями | Отдельный опыт LR-003. Использовать общую консервативную область encode/decode, сохранение исходной цели и полный экран при любой неопределённости. |
| Расширить оптимизацию на все материалы и сцены | Отложено. [Два профиля](../experiments/E024/hardware.md) показывают дорогую партию внутри дома. Уличный профиль отсутствует, а один вызов не объясняет всю стоимость кадра. |

Новые диагностические средства допускаются только для сопоставления одинаковых кадров и подтверждения выполнения выбранного пути. Использовать существующие счётчики и `Trial::step`, сохранив уличный протокол. Для ручной игры действует ограничение [PLAY-004](../TECHNICAL.md#play-004-и-режим-unattended). Протокол аппаратной приёмки и критерии отказа находятся в [ТЗ](../experiments/E025.md#решение-на-устройстве).
