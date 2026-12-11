# Техническая архитектура и дорожная карта

## Проверенные факты v0.9.1

База `558acf9faadf0f5871709b6a565160ca96e4a5bc`. Rust, Bevy 0.20.1, wgpu 30, Naga, Winit, локальные модификации зависимостей. Все ссылки ниже закреплены на теге; при правках читать точный SHA рабочего дерева.

- [engine/nvforever/Cargo.toml](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/engine/nvforever/Cargo.toml): `wgpu = { version = "30", default-features = false, features = ["vulkan"] }`. Также wgpu-ffx и dev-dependency noop. Явное включение GLES отсутствует в этой зависимости; итоговое дерево ещё не проверено. Cargo features объединяются для совместимых экземпляров зависимостей.
- [engine/vendor/bevy_render/Cargo.toml](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/engine/vendor/bevy_render/Cargo.toml): предусмотрена `gles = ["wgpu/gles"]`. [engine/Cargo.toml](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/engine/Cargo.toml): локальные patches Bevy/wgpu-hal/Naga/Winit и др.
- [settings.rs](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/engine/vendor/bevy_render/src/settings.rs#L77-L92): `Backends::from_env()` используется для выбора бэкенда; по умолчанию Functionality priority.
- [renderer/mod.rs](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/engine/vendor/bevy_render/src/renderer/mod.rs#L232-L250): создание raw Vulkan instance условно при Backends::VULKAN; иначе Instance::new. Но путь создания устройства при raw_vulkan_init отдельно вызывает create_raw_device (строки 370–384); **его поведение для GL необходимо проверить**, нельзя считать весь путь исправленным. В 316–319 вывод AdapterInfo и предупреждение о CPU; в 383–384 debug Limits/Features.
- [settings-reference.md](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/docs/settings-reference.md): FSR/DLSS требуют Vulkan, SGSR 2 использует compute. Наличие vanilla режима не гарантирует, что несовместимые пайплайны не инициализируются.

## Этапы, последовательно

1. **A — сборка.** Проверить feature graph, активировать wgpu/gles, сохранить Vulkan. Если потребуется, bevy_render/gles; убедиться, что активирован соответствующий wgpu-hal. Получить бинарник. Не менять Rust-код заранее.
2. **B — адаптер и устройство.** WGPU_BACKEND=gl, AdapterInfo, features/limits. Проверить raw_vulkan_init, create_raw_device, ash, Device::as_hal, memory_budget.rs, frame_pace.rs и другие backend-specific вызовы. Если обращение к Vulkan обязательно — условный путь по backend, безопасное отсутствие метрики или функциональный fallback; не подделывать данные.
3. **C — окно.** EGL/Wayland и X11/XWayland, present_modes, EGLConfig, Invalid surface, BadNativeWindow, Surface::configure. Проверять реальные ошибки, не патчить заранее. Не использовать программный рендеринг как критерий успеха.
4. **D — основной рендеринг.** Compute shaders, GPU preprocessing/culling, indirect draws, storage buffers/textures, binding arrays, лимиты ресурсов, форматы текстур, WGSL→GLSL через Naga. Проверить традиционный CPU preprocessing/culling, существующие fallback, базовый PBR, ландшафт, тени, освещение, анимацию. Изучить реальные сообщения валидации.
5. **E — упрощение эффектов.** Сначала штатные настройки vanilla/low, отключение FSR/DLSS/SGSR2, SSAO, SSR, объёмных облаков/тумана, RTGI/сложного GI, сложных теней, сглаживания и постобработки, frame generation. Если эффекты продолжают компилировать несовместимые шейдеры, отключать создание конкретных plugin/pipeline в Legacy, а не только скрывать результат. Не отключать бездумно базовое освещение.
6. **F — играбельность.** Меню → новая игра → дом Митчелла → внешний мир → сохранение/загрузка → длительная сессия; см. TESTING.md. Замеры FPS/frametime/CPU/GPU/RAM и Vulkan regression. Перенос на свежую upstream версию — отдельный этап.

## Сторонний ориентир

[Bevy issue #22220](https://github.com/bevyengine/bevy/issues/22220): в предыдущем исследовании найден отчёт от 19.07.2026 о Haswell HD 4400, Bevy 0.19, wgpu 29, Mesa 25.1.5, Pop!_OS 24.04. Сообщалось об аппаратном Gl после включения backend, проблемах EGL/present modes/surface и SSAO, CPU preprocessing. Это вторичный отчёт, не собственный эксперимент; перед заимствованием патча открыть конкретный комментарий и сравнить версии. Не переносить патчи 0.19 автоматически в 0.20.1.

## Ограничения

OpenGL 4.6 в Mesa не равнозначен поддержке всех требований WebGPU/wgpu. GL-бэкенд может не иметь нужных features/limits даже при достаточно высокой версии API. Компиляция с gles лишь первый эксперимент. Возможный объём правок неизвестен. Не обещать скорость, стабильность или полную совместимость. Не переносить чужие игровые ресурсы и не нарушать clean-room ограничения upstream.
