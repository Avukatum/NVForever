# Актуальная сборка Legacy

## Обычная новая сборка
[Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) → Run workflow → branch main:
- experiment: следующий E после анализа предыдущего аппаратного результата.
- source_sha: **пусто** (workflow один раз разрешает HEAD legacy-opengl, проверяет 40 hex и checkout, записывает SHA/source_selection в manifest).
- use_cache=true, keep_debug_info=true для диагностики.
Проверить до dispatch, что нужный код уже в HEAD legacy-opengl. Не редактировать workflow ради номера. GitHub connector не предоставляет dispatch; запускает владелец. Не запускать release. Не создавать резервную ветку ради каждого E.

## Повтор старой сборки
Вводить точный 40-символьный source_sha из manifest/журнала/Actions, проверить достижимость и соответствующий workflow/параметры. Для E004–E007 и первоначальной E008 прежние workflow и launcher; новая инфраструктурная ревизия отличается от исторической. Не полагаться на Re-run jobs с пустым source_sha (может разрешить другой HEAD). Явный неверный SHA должен остановить сборку, не подменять новым. SHA и результаты см. [EXPERIMENTS](EXPERIMENTS.md); текущий — [STATUS](STATUS.md).

## Что выполняется
Ubuntu 24.04 standard runner, engine workspace, `cargo build --release --locked -p nvforever --features wgpu/gles -j 4`; сохраняется Vulkan. Feature graphs, game-data/permissions/pin guards, launcher mock, shader tests (E008+ raw depth), ldd/glibc, CLI help, лицензии, schemas/lang, manifest и SHA256. Диагностика отдельно даже при failure. Rust локально не требовать. Полный upstream ci.yml/release.yml/android.yml manual; релиз только по поручению, scope-appropriate CI при необходимости. Обычные docs pushes запускают лёгкий game-data-guard.

## Артефакты и запуск
Один raw `nvforever-legacy-eNNN-linux-x86_64.tar.gz` (archive:false), diagnostics отдельным artifact; retention 7 days, скачивать до удаления/истечения. Сохранить manifest/checksums; распаковывать отдельно от предыдущих версий. Не смешивать профили/исходники. [TESTING](TESTING.md) — запуск. При CI failure открыть jobs/steps и первый существенный error, записать фактический run. Не считать guard компиляцией.

## Кэш
Swatinem/rust-cache pinned d1527c8f67ef9af357290475d4af4b0fab8f12e0, engine -> target; shared key legacy-linux-x86_64-release-gles-vulkan-v1, scope main, без SHA/E. Cargo fingerprints, lock/config/env/toolchain; vendored path deps могут пересобираться. Не подменять fingerprints; use_cache=false при подозрении. Cache immutable, eviction; не включать платные лимиты. Измерять restore/save, hit/partial, cargo timings, disk, wall time; не обещать ускорение. Не ставить sccache или incremental поверх без измерений. Подробнее [ADR-002](decisions/0002-build-infrastructure.md).

## Уменьшение ELF
Сохранять debug info до завершения crash диагностики. В будущей нужной сборке keep_debug_info=false применяет strip --strip-debug только копии. Для локального измерения после разрешения BUILD-001, в каталоге релиза:
```bash
df -h .
ls -lh nvforever-gl
command -v strip
# Только если nvforever-gl-small ещё не существует:
strip --strip-debug -o nvforever-gl-small nvforever-gl
ls -lh nvforever-gl nvforever-gl-small
sha256sum nvforever-gl nvforever-gl-small
```
Оригинал не удалять; новый SHA отличается от manifest, не подменять executable и не обходить launcher checksum. Сравнение отдельной копии и backtrace организовать отдельно, без новой сборки только ради размера. Формат архива уже проверен; размер/диагностика — BUILD-001.

## Откат
Не force push. Воспроизвести старый SHA или revert конкретный патч в legacy-opengl; восстановление triggers — из родителей инфраструктурных commits, см. ADR-002. Сохранить достижимость старых SHA. Актуальный workflow: [legacy-build.yml](../../.github/workflows/legacy-build.yml). Исторические данные: [исходный BUILD.md](archive/2026-12-12-pre-reorg/BUILD.md) и [исходный BUILD-OPT-001.md](archive/2026-12-12-pre-reorg/BUILD-OPT-001.md).
