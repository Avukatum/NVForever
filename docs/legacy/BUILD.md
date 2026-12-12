# Актуальная сборка Legacy

## Обычная новая сборка
[Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml) → Run workflow → branch main:
- experiment: следующий E после анализа предыдущего аппаратного результата.
- source_sha: **пусто** (workflow один раз разрешает HEAD legacy-opengl, проверяет 40 hex и checkout, записывает SHA/source_selection в manifest).
- use_cache=true, use_compiler_cache=true (эксперимент CI-004), keep_debug_info=true для диагностики. При проблемах отключать только use_compiler_cache, сохраняя v1; use_cache=false отключает оба.
Проверить до dispatch, что нужный код уже в HEAD legacy-opengl. Не редактировать workflow ради номера. GitHub connector не предоставляет dispatch; запускает владелец. Не запускать release. Не создавать резервную ветку ради каждого E.

## Повтор старой сборки
Вводить точный 40-символьный source_sha из manifest/журнала/Actions, проверить достижимость и соответствующий workflow/параметры. Для E004–E007 и первоначальной E008 прежние workflow и launcher; новая инфраструктурная ревизия отличается от исторической. Не полагаться на Re-run jobs с пустым source_sha (может разрешить другой HEAD). Явный неверный SHA должен остановить сборку, не подменять новым. SHA и результаты см. [EXPERIMENTS](EXPERIMENTS.md); текущий — [STATUS](STATUS.md).

## Что выполняется
Ubuntu 24.04 standard runner, engine workspace, `cargo build --release --locked -p nvforever --features wgpu/gles -j 4`; сохраняется Vulkan. Feature graphs, game-data/permissions/pin guards, launcher mock, shader tests (E008+ raw depth), автономный Rust test агрегации GPU-проходов при наличии модуля (E010+), ldd/glibc, CLI help, лицензии, schemas/lang, manifest и SHA256. Диагностика отдельно даже при failure. Rust локально не требовать. Полный upstream ci.yml/release.yml/android.yml manual; релиз только по поручению, scope-appropriate CI при необходимости. Обычные docs pushes запускают лёгкий game-data-guard.

## Артефакты и запуск
Один raw `nvforever-legacy-eNNN-linux-x86_64.tar.gz` (archive:false), diagnostics отдельным artifact; retention 7 days, скачивать до удаления/истечения. Сохранить manifest/checksums; распаковывать отдельно от предыдущих версий. Не смешивать профили/исходники. [TESTING](TESTING.md) — запуск. При CI failure открыть jobs/steps и первый существенный error, записать фактический run. Не считать guard компиляцией.

## Кэш
Swatinem/rust-cache pinned d1527c8f67ef9af357290475d4af4b0fab8f12e0, engine -> target; shared key legacy-linux-x86_64-release-gles-vulkan-v1, scope main, без SHA/E. Cargo fingerprints, lock/config/env/toolchain; vendored path deps могут пересобираться. Не подменять fingerprints; use_cache=false при подозрении. Cache immutable, eviction; не включать платные лимиты. Измерять restore/save, hit/partial, cargo timings, disk, wall time; не обещать ускорение. sccache теперь добавлен как измеряемый эксперимент CI-004, incremental не включён. Подробнее [ADR-002](decisions/0002-build-infrastructure.md).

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

## CI-004: дополнительный кэш компилятора (2026-12-12)
[решение] Поверх существующего rust-cache v1 добавлен экспериментальный sccache v0.21.0 (официальный Linux x86_64 musl release, SHA256 178e37c0b0d48f8f95f72b6ea9e1f2c1327be93822dc98de36d25c851dc65c80 проверяется перед распаковкой). Не заменяет v1 и не меняет его ключ/cleanup. Кэш sccache — локальный диск runner, лимит 3G; actions/cache restore/save pinned caa296126883cff596d87d8935842f9db880ef25 (v5) сохраняет rolling snapshots, ключ включает Linux/x64, Rust/sccache versions, run_id/attempt; общий restore-prefix позволяет использовать последний snapshot между SHA. Нет внешнего платного backend, не увеличивать storage limits; следить за eviction и ростом общего repo cache. Прямой verified download выбран вместо дополнительного installer action. При ошибке установки/старта wrapper не передаётся в Cargo; restore/save optional, SCCACHE_IGNORE_SERVER_IO_ERROR=1 для отказов IO (не универсальная гарантия). RUSTC_WRAPPER задан только для двух cargo compilation steps; release/debug info/j4/linker/backend/guards/locked/launcher/packaging неизменны. CARGO_INCREMENTAL=0 сохранён; sccache не гарантирует кэширование bin/link или build scripts. Не включать use_compiler_cache при use_cache=false.
[план] Обычный dispatch: main, experiment, source_sha пусто, use_cache=true, use_compiler_cache=true, keep_debug_info=true. Чтобы вернуться к прежнему поведению, оставить use_cache=true и снять только use_compiler_cache; false для use_cache отключает оба. Первый новый run формирует дополнительный cache, поэтому может быть медленнее E009; выигрыш ожидается при следующем warm compiler-cache run, если ключи rustc совпадают. Старый v1 cache 1.11 GB остаётся доступен, пока не вытеснен. Измерять wall/build/shader, restore/save, sccache-stats.txt/json (hits/misses/errors/non-cacheable), sccache-disk.txt, manifest compiler_cache_active/restored_key, размер snapshot, Cargo timings. Не обещать 5–10 минут. Если ускорения нет или overhead велик, отключить sccache и исследовать причины freshness/критический путь отдельно. Не подделывать mtime/fingerprints. Не запускать новую полную сборку только ради кэша; E009 hardware остаётся следующим действием. Статический review и readback; настоящий CI/попадания ещё не проверены. Источники: https://github.com/mozilla/sccache/blob/main/docs/Rust.md ; https://github.com/mozilla/sccache/blob/main/docs/Local.md ; https://github.com/mozilla/sccache/releases/tag/v0.21.0 ; https://github.com/actions/cache ; https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching .

## Проверка E010+ (2026-12-12)
Добавлена лёгкая standalone проверка `perf_overlay/gpu_passes.rs` через установленный rustc --test, без сборки engine dependencies, перед restore кэша; при отсутствии файла у исторического source SHA — явно SKIP. Лог в legacy-diagnostics/gpu-pass-tests.txt. Это не заменяет integration release build, full engine tests/clippy или аппаратное тестирование. Ни v1, ни sccache keys/flags, release command, package, backend и права не менялись. E010 — первый необходимый run после внедрения sccache; E009 hardware уже проанализирован. Новый CI ещё не запущен.
