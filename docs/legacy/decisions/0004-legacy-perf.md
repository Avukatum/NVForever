# ADR-004 — измерить Legacy и исключить скрытую 3D под intro
Дата 2026-12-12. Принято для E009; аппаратная проверка не выполнена.

## Контекст
E008 достиг дома, но 5–6 FPS по владельцу. Нет контролируемых измерений main/render/wait/GPU. Сравнение WineD3D — ориентир, не доказательство конкретного bottleneck. Fullscreen intro закрывает сцену непрозрачным UI, а main menu already holds cameras (menu_view.rs, intro.rs).

## Альтернативы
- Сразу уменьшать тени, разрешение, количество объектов/систем: отклонено, меняет качество или механику без доказательства.
- Отдельный видеорендерер / новый render graph: отклонено, дублирует штатный UI и создаёт риск для Vulkan.
- Только новый trace build с profile feature / Tracy: отложено, дороже и инструментирование меняет нагрузку; встроенные FPS/SPLIT/LOADED уже есть. --log-frame-times меняет sync; JSONL capture starts at startup and caps at 60s.
- Reuse camera hold + existing overlay periodic log: выбран, не меняет видимый preset; проверяемая гипотеза, обратимость без новой сборки.

## Решение
Actual Gl + non-script Intro::is_playing, reuse existing MenuHeld and default UI camera, Last disable and First restore before shadow cascades. No decoder/audio/input changes; scripted PlayBink unchanged. Env NVF_LEGACY_INTRO_3D=1 bypass. Launcher sets moderate info+warnings, NVF_FPS_LOG=5, diagnostic SPLIT/LOADED default (explicit 0 off, no env preserves normal engine setting). Manifest provenance printed. Keep hardware guard, Low, Vanilla, MSAA1, 1280×800, sync, validation, Vulkan.
Commits 2ae6aabcf4644ee0ebcbb56d688e510db2dedf24 / dfc55019582d319e9bfd64d6fe9482c4ad6f0752.

## Последствия и пересмотр
SPLIT reports elapsed scopes, not summed CPU/GPU critical path; GPU unavailable not zero; detail collection may cost time. UI camera switching may need a transition frame; pipeline warmup may move to first visible scene. Actual intro/skip/natural end and first frame require test. If regression, use bypass, capture log; revert narrow commit if needed. After measurement pick targeted gameplay optimization, not speculative quality reduction. See [E009](../experiments/E009.md), [BACKLOG](../BACKLOG.md), [TESTING](../TESTING.md).
