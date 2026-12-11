# Нативные тесты и критерии приёмки

Тестирует владелец на Ubuntu 26.10 и Intel Iris Pro 5200. WSLg/CI не подтверждают настоящий Haswell OpenGL. Использовать законно приобретённую игру; не загружать ESM/BSA/сохранения в публичный GitHub.

## Предварительная диагностика

```bash
glxinfo -B
eglinfo -B
vulkaninfo --summary
printf 'Session: %s\n' "$XDG_SESSION_TYPE"
```
Если утилит нет, установить соответствующие mesa-utils/vulkan-tools при необходимости. Версии драйвера, GPU, session type записать. Сохранить копию пользовательской конфигурации и тестировать на отдельной копии релиза. Точный путь NVForever.ini и команды запуска сверить с launcher/документацией данной версии, не править неизвестные ключи. Для первого теста vanilla/low, 1280×720, дополнительные эффекты выключены. По проверенному tools/release/nvforever.sh v0.9.1 официальный wrapper задаёт NVF_PLAY_SCRIPT_FUNCTIONS, --esm-schema и --nif-schema. Для эксперимента копировать wrapper и заменить только имя бинарника либо использовать эквивалентные аргументы ниже. Всегда NVF_REPORTS=0; передавать --data с путём к законной копии игры (заменить /path/to/FalloutNV своим путём).

## Дешёвый тест готового релиза

До новой сборки допустимо проверить официальный Linux-бинарник v0.9.1 с WGPU_BACKEND=gl. Под Windows аналогичный тест завершился Unable to find a GPU; это не доказывает отсутствие GL в Linux-сборке. Из каталога релиза, с обычными аргументами и окружением официального launcher/script:
```bash
set -o pipefail
NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=full \
RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug' \
./nvforever.sh --data "/path/to/FalloutNV" 2>&1 | tee ~/nvforever-stock-gl.log
```
Проверенный официальный wrapper v0.9.1 не переопределяет WGPU_BACKEND. При желании отдельно диагностировать штатный Vulkan (vulkaninfo, реальный ICD; VK_LOADER_DRIVERS_SELECT='*hasvk*' только после проверки имени ICD и поддержки фильтра драйвером). Не смешивать результаты с GL.

## Legacy

E003 уже скачан и распакован владельцем; не скачивать повторно. Проверить локальный SHA256SUMS.txt из распакованного tar.gz, если ещё не проверен. Не выполнять strip до первого аппаратного теста. Использовать текущий unstripped бинарник рядом со схемами и ресурсами официального Linux-релиза v0.9.1. В Bash из каталога релиза (путь /path/to/FalloutNV заменить реальным путём к игре, при пробелах заключить в кавычки):
```bash
set -o pipefail
NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=1 \
RUST_LOG='info,bevy_render=debug,wgpu_core=warn,wgpu_hal=warn' \
NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" \
--data "/path/to/FalloutNV" 2>&1 | tee ~/nvforever-legacy-gl.log
```
Для первого запуска достаточно умеренного фильтра выше; после завершения или падения проверить код возврата (сразу после pipeline: `echo $?`), наличие аппаратного AdapterInfo, устройство и окно. Если требуется больше деталей, повторить только нужный тест с RUST_BACKTRACE=full и RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug', сохранив в отдельный файл. Если логирование не применилось, проверить реализацию LogPlugin/настройки на точном SHA. Не считать компактный фильтр аппаратным тестом сам по себе.

Если EGL/Wayland вызывает ошибку, отдельный тест XWayland (DISPLAY должен быть задан):
```bash
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
NVF_REPORTS=0 WGPU_BACKEND=gl RUST_BACKTRACE=1 \
RUST_LOG='info,bevy_render=debug,wgpu_core=warn,wgpu_hal=warn' \
NVF_PLAY_SCRIPT_FUNCTIONS="$PWD/schemas/script/functions.json" \
./nvforever-gl --esm-schema "$PWD/schemas/fnv" --nif-schema "$PWD/schemas/nif" \
--data "/path/to/FalloutNV" 2>&1 | tee ~/nvforever-legacy-gl-x11.log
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

Для сокращения передаваемого журнала не обрезать исходник: сначала сохранить полный локальный лог, затем посмотреть размер и ключевые строки:
```bash
du -h ~/nvforever-legacy-gl.log
grep -inE 'AdapterInfo|backend:|device_type:|panic|error|validation|EGL|surface|Unable to find' ~/nvforever-legacy-gl.log | head -n 100
tail -n 100 ~/nvforever-legacy-gl.log
```
Это обзор, а не замена первому полному сообщению об ошибке и backtrace; если ошибка не попала в выборку, извлечь её с контекстом. При успешном запуске не держать verbose debug во время длительной игры/замеров. В репозитории сохранять только существенные санитизированные фрагменты и ссылки на конкретный тест.

До публикации вырезать домашние пути, имена, идентификаторы, токены, игровые данные; оставить технические фрагменты, версии и ошибки. Артефакты Actions имеют ограниченный срок хранения; существенные очищенные выводы перенести в EXPERIMENTS.md. Не публиковать полные логи без проверки.
