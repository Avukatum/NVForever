# Тестирование и приёмка

## Текущий аппаратный тест
Владелец скачивает именно E008 rebuild из [STATUS](STATUS.md), распаковывает отдельно. Из доступного для записи каталога с executable, launcher и manifest:
```bash
grep -Fx 'source_sha=4597ee869faeea94d4922a53b3b8648ba7278fe1' manifest.txt &&
sha256sum -c SHA256SUMS.txt &&
./run-legacy-gl.sh "$PWD/../FalloutNV"
```
Если игра не соседняя, заменить последний путь фактическим корнем игры или Data. Для следующих E брать фактический SHA из STATUS, не копировать E008 проверку. Launcher сам проверяет manifest/checksums, создаёт отдельный test-home-eNNN, hardware GL, Vanilla, Low, windowed 1280×800, MSAA 1, upscaler/frame-generation off, FPS, ru/CP1251, reports off. Не добавлять произвольные overrides. Лог mktemp `nvforever-legacy-eNNN-YYYYMMDD-HHMMSS-XXXXXX.log` **рядом с приложением**, полный stdout/stderr и exit code; не копировать длинный терминал в чат, приложить файл. Не коммитить сырой лог/личные пути.

Проверить Intel P5200 IntegratedGpu / GL, не llvmpipe/CPU; меню → New Game → intro → видимая управляемая 3D. Для GL-009 отсутствие прежней raw-depth fatal в alpha pipeline и прохождение прежней точки сбоя обязательны; отдельно наблюдать прозрачность/частицы/дым, тени и воду/SSR/refract, визуальный soft fade. Если crash — первая существенная ошибка, стадия, exit, лог; не повторять тот же тест без анализа. При успехе — лог, FPS, визуальное поведение, движение и последующие уровни. Vulkan runtime не повторять без согласования при недоступном GPU.

## Уровни успеха
| ID | Критерий |
|---|---|
| T0 | CI success, SHA256, manifest |
| T1 | Intel IntegratedGpu / Gl, аппаратный backend, не software |
| T2 | device, surface/present успешно |
| T3 | Видимый кадр и управляемое меню |
| T4 | New Game, intro, дом доктора Митчелла, текстуры, анимация и ввод |
| T5 | Внешний мир: ландшафт, свет, NPC, прозрачность, вода, тени |
| T6 | Независимое тестовое сохранение/загрузка и повторный запуск |
| T7 | Длительная игровая сессия, время и число вылетов |
| T8 | FPS/frametime/CPU/GPU/RAM, одинаковая сцена/разрешение, WineD3D сравнение |
| T9 | Vulkan runtime на поддерживаемом GPU, иначе UNTESTED |

Записывать PASS/FAIL/UNTESTED по каждому релевантному критерию, SHA, run, ОС/session/driver/backend, preset, разрешение, наблюдение и первый error. Успех T0 не подтверждает T1+, окно не подтверждает T4+. Не стирать старый профиль до завершения диагностики. Проверка Low: фактический preset/mapped rows и restart, не название в меню.

## Функциональные критерии
LOC-001/002: визуально русский пункт, меню/настройки, кириллица DLC/диалогов без mojibake, список языков Raster/Sharp, сохранение, английский fallback, автокодировка; отдельные синтетические тесты. Явные ru/CP1251 в логе не означают исправление. DISP-001: 800×500, 960×600, 1280×800, 1440×900, 1680×1050, 1920×1200 и native как предложенные варианты, реальный render target, аспект/UI/mouse, persist и window/native. GL восстановления: см. BACKLOG и TECHNICAL, проверять визуально, Vanilla/Enhanced и Vulkan отдельно. Не повторять отменённый Vulkan FPS baseline E003.

## При необходимости: preflight
```bash
echo "$XDG_SESSION_TYPE"
glxinfo -B
vulkaninfo --summary
```
Если утилит нет, не устанавливать и не запускать лишние тесты без необходимости; GLX не доказывает EGL. Для исторических запусков точные команды и исходные логи — [исходный TESTING.md](archive/2026-12-12-pre-reorg/TESTING.md).
