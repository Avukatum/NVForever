# Сборка без локального Rust: GitHub Actions

## Решение

Локальные исходники, Cargo cache и target не нужны. Владелец скачивает только артефакт. Оценка 40–50 ГБ ранее была запасом на весь локальный процесс, а не размером репозитория. Хранение fork-объектов и свободное место CI — разные ресурсы.

Стандартные runner для публичных репозиториев обычно бесплатны; актуальные лимиты см. [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) и [billing](https://docs.github.com/en/billing/managing-billing-for-your-products/managing-billing-for-github-actions/about-billing-for-github-actions). Не использовать платные runner, self-hosted или внешние сервисы без разрешения. Место на runner измерять, а не выводить из заявленных 14 GB SSD. Успех upstream CI — ориентир, не гарантия.

## Подтверждённая конфигурация upstream

[release.yml v0.9.1](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/.github/workflows/release.yml): ubuntu-24.04, Rust stable, системные зависимости libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev; pinned actions. Корень и engine — отдельные Cargo workspace. Upstream собирает:
```bash
cargo build --release --locked -p fnvtool -p nvf-launcher
(cd engine && cargo build --release --locked -p nvforever -p nvf-viewer)
```
Для первой проверки собираем только nvforever. ubuntu-24.04 предпочтительна для совместимости glibc (2.39); целевая архитектура x86_64-unknown-linux-gnu. Версию rustc/cargo фиксировать в manifest; не утверждать неподтверждённый MSRV. Смотри [development.md](https://github.com/LootJunkieAzza/NVForever/blob/v0.9.1/docs/development.md).

## План workflow (ещё не создан и не проверен)

- Файл .github/workflows/legacy-build.yml на default branch; только workflow_dispatch, без push/tag/release триггера. Вход — проверяемый ref экспериментальной ветки, по умолчанию legacy-opengl. Checkout именно этого ref с записью git rev-parse HEAD; не собирать main по умолчанию. Не исполнять чужие произвольные PR. Минимальные permissions: contents: read; без секретов, release upload или публикации пакетов. Зафиксировать проверенные SHA используемых Actions; ориентироваться на upstream.
- ubuntu-24.04, таймаут, concurrency (не плодить одновременные сборки), Rust stable; вывод rustc -Vv, cargo -V, uname -m, free -h, df -h. Системные зависимости из release.yml; EGL/GL dev-пакеты добавить только если требуются. build-essential/pkg-config при необходимости. Проверить место до/после checkout, установки пакетов, resolution и сборки. Не включать огромный cache первой попытки.
- В engine сначала проверить стандартный и экспериментальный feature graph. Затем сборка release; никаких target-cpu=native, изменений release profile или удаления Vulkan.
```bash
set -euo pipefail
cd engine
cargo tree --locked -p nvforever -e features -i wgpu
cargo tree --locked -p nvforever --features wgpu/gles -e features -i wgpu
cargo tree --locked -p nvforever --features wgpu/gles -e features -i wgpu-hal
cargo build --release --locked -p nvforever --features wgpu/gles -j 4 2>&1 | tee build-gl.log
```
Если несколько версий, уточнить package ID; если lockfile требует изменения, изучить минимальный diff без --locked в отдельном эксперименте, зафиксировать проверенный Cargo.lock, затем повторить --locked. Не выполнять cargo update без причины. Если feature не активна, рассмотреть явное добавление gles в engine/nvforever/Cargo.toml, не удаляя vulkan.
- Проверить результат: file, ldd, objdump -T (GLIBC_*), sha256sum. Ожидается engine/target/release/nvforever. Подготовить tar.gz с сохранением executable bit; SHA256, manifest (upstream base, actual SHA, rustc/cargo, features, command, runner OS), feature tree и очищенный build log. Загружать отдельным Actions artifact (разумная retention, например 7 дней); на ошибке сохранять диагностические логи, но не весь target. Не включать секреты или игровые данные.
- При ENOSPC: измерить du -sh для target, cargo cache, checkout; удалить только ненужные предустановленные toolchain при подтверждённой необходимости, не трогать зависимости сборки; рассмотреть снижение jobs при OOM. Не путать нехватку диска и RAM. Не обещать успешную сборку до её результата.

## Установка и откат

Скачивание: Actions → конкретный run → Artifacts, сверить SHA256 и commit. В копии официального Linux-релиза **той же версии 0.9.1** положить бинарник рядом с оригинальным, не заменяя его без резервной копии. Сохранить структуру launcher, schemas, lang, scripts, ресурсы. Проверить, как официальный скрипт задаёт cwd, аргументы и окружение; при необходимости создать локальную копию скрипта с изменённым именем исполняемого файла. Убедиться, что автообновление не перезаписывает эксперимент. Не устанавливать в оригинальную папку FalloutNV и не перезаписывать сохранения.

```bash
chmod +x ./nvforever-gl
file ./nvforever-gl
ldd ./nvforever-gl | grep 'not found'
```
Отсутствие вывода grep не подтверждает наличие всех динамически загружаемых библиотек. Для отката — запустить оригинальный nvforever с исходной конфигурацией. Смотри TESTING.md.

## Управление через GitHub

Владелец может включить Actions в форке через вкладку Actions, если GitHub просит разрешение. Ручной Run workflow доступен после размещения workflow на default branch. Подключённый GitHub API умеет читать логи и артефакты; возможность записать workflow или запустить новый dispatch проверяется отдельно (ручной запуск через браузер — нормальный путь). Не менять оригинальные release.yml, ci.yml, android.yml, game-data-guard.yml. Не создавать тег/релиз на этапе эксперимента.
