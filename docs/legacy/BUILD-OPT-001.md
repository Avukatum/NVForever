# BUILD-OPT-001 — инфраструктура Legacy (2026-12-12)

## Состояние и измерения

- E006 legacy run 48866232724: 25m19s; upstream CI 48864489574: 41m52s.
- E007 legacy run 48874887139: 22m26s; upstream CI 48873539882: 26m14s. Это wall time, не сумма runner minutes.
- E008 run 48922427347: 26m12s; shader regressions 1m40s; build 22m45s; target 7.9G; ELF 1500729048 bytes. Rust 1.100.1. Архив удалён/отсутствует; diagnostics 16595775494 сохранён. Hardware pending.
- Причина сообщения GitHub о disabled workflows не доказана; не считать превышением квоты. Унаследованный CI реально расходовал ресурсы на изменение сборочного YAML.
- Коммиты: legacy-opengl 4597ee869faeea94d4922a53b3b8648ba7278fe1 (launcher и triggers, движок неизменён); main 5fdf63d24cee33c5603bc2ba1d2c1d9eb3986779 (параметризация, кэш, guards и метрики). Исходный E008 9f4d2be2d16055eb01da9c6a4e2ebbad6dee731d сохранён предком.

## Процесс

На main запускается только ручной [Legacy OpenGL build](https://github.com/Avukatum/NVForever/actions/workflows/legacy-build.yml). Inputs experiment (E008, E009 и далее), source_sha (40 lowercase hex, точный коммит рабочей ветки; агент проверяет достижимость при подготовке), use_cache=true, keep_debug_info=true. Checkout точного SHA и проверка HEAD; manifest фиксирует source, workflow SHA, run, Rust, команду, upstream base и размеры. Номер из manifest определяет launcher log, profile, архив. Launcher проверяет единственный идентификатор E + >=3 цифры, checksum, схемы/ru, сохраняет exit status, hardware GL и уникальные полные логи рядом с приложением. Vulkan feature сохранён. E008+ GL-009 test обязателен. Для исторических E004–E007 использовать старые workflow SHA и их pins, не подменять архивы.

E008 rebuild inputs: E008, 4597ee869faeea94d4922a53b3b8648ba7278fe1, cache true, debug true. Отличия от исходного E008 только infrastructure. Скачивать raw tar.gz, не удалять артефакт до сохранения копии; diagnostics и архив retention 7 days как прежде. E009 готовить только после hardware E008; новые source commits идут в legacy-opengl без обязательных backup branches; main workflow не редактируется при каждой версии.

## Кэш и альтернативы

Выбран Swatinem/rust-cache pinned d1527c8f67ef9af357290475d4af4b0fab8f12e0 (такой же action upstream), engine -> target; root workspace не компилируется отдельно, path crates участвуют в engine target. Shared key legacy-linux-x86_64-release-gles-vulkan-v1; scope main, без SHA/номера; rustc 1.100.1 (фактический E008), Cargo manifests/lock/config/env и Cargo fingerprints. Workspace artifacts и Cargo bin не кешируются; vendored path dependencies могут пересобираться, особенно Naga/wgpu/Bevy и их dependents. Не подменять Cargo fingerprints и не игнорировать lock. Смена компилятора/feature/profile требует проверки ключа; при необходимости увеличить суффикс v1, при подозрении use_cache=false. GitHub cache immutable, fallback по совместимому префиксу, eviction/retention и общий лимит по умолчанию 10 GB, не увеличивать платный лимит. Cache hit не означает отсутствие компиляции; false может означать partial restore. Первый холодный запуск может даже дольше из-за save; E009 даст первое сравнение. Сохранение зависит от успешного job и доступного лимита; не обещать ускорение заранее.

Альтернативы: actions/cache требует самостоятельных путей, очистки и ключей; sccache компиляторный кэш может лучше переиспользовать отдельные crate compilation, но линковка executable не кешируется и нужен отдельный backend/измерение, не наслаивать пока на rust-cache. Cargo reuse на эфемерном runner без сохранения target не помогает между запусками; incremental/release-quick у upstream полезен для локальных последовательных компиляций, но изменяет codegen/раздувает target. Сохранены release, line tables, j4, системный linker, обе backends; не менять без профилирования. Checkout shallow exact SHA. apt install оставлен для надёжности. No paid runners. Не менять retention и размер бинарника ради непроверенного выигрыша; strip-debug только копии при keep_debug_info=false.

Сборка сохраняет cargo --timings HTML для shader/build, time в логах, resources before/after cache/final, archive size и ELF sizes, cache_exact_hit; restore/save duration и compressed transfer size смотреть в Actions step logs, post-save происходит после upload diagnostics; суммарные длительности из Actions run. Пока нет измерения нового cache; точный объём/эффективность ещё не проверены. Concurrency serial group уже была, cancel-in-progress false; GitHub может заменить queued run при нескольких dispatch, не запускать пачку. Полные compilation/test logs сохраняются.

Источники: https://github.com/Swatinem/rust-cache ; https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching ; https://github.com/mozilla/sccache/blob/main/docs/Rust.md ; https://doc.rust-lang.org/cargo/reference/profiles.html .

## Ветки и workflows

Оставить main (docs+controller) и legacy-opengl (code+source launcher); legacy-e004 ca83e9e7857460abae63100ce49e00910ece94b8, legacy-e005 ca6089c7be7cd72b38e49e718ce340f310b88395, legacy-e006 2b333e128b5a38767c70984f29dbe76c6df21ddc, legacy-e007 b25740438f52c1ca6b6050238759dc29286479e5 — проверены как ancestors original E008 (ahead 16/12/6/3, behind 0). Open PRs отсутствуют. Можно удалить четыре refs через GitHub UI после повторной проверки ancestry/PR; подключённый GitHub не поддерживает delete-ref, поэтому фактически не удалены. Не создавать новых backup refs/tags, не force push.

ci.yml, release.yml, android.yml на обеих сохраняемых ветках только workflow_dispatch, jobs сохранены; старые комментарии upstream о triggers исторические. Не запускать release без отдельного поручения (публикует). game-data-guard на push main/legacy-opengl, PR, manual; main guard добавляет workflow permission/pin checker; те же guard checks повторяются на точном checkout source перед Rust. Проверки лицензий, зависимостей, lock, regressions, checksum, manifest и raw archive сохранены. Полный upstream CI с clippy/тестами/advisories/Windows оставлен ручным; запускать при изменениях, требующих этих проверок, и перед релизом. Восстановление исходных triggers: брать соответствующие workflow файлы из родителей 4597ee869faeea94d4922a53b3b8648ba7278fe1 и 5fdf63d24cee33c5603bc2ba1d2c1d9eb3986779, делать обычный отдельный commit (не force push); не откатывать документацию или код движка. Исторические ветки пока содержат старые workflows — не запускать их.

## Проверки и незавершённое

- API: успешные E008 CI и guards 48925152687, 48925269281, no open PR; реальное отсутствие архива.
- Launcher Git blob ecd6448f3e295f7d2f38b089f35f718bba6d279f совпал с локальной копией, bash -n PASS. Mock E008/E009: два уникальных лога, флаги, отдельный профиль, stderr, exit 42, malformed/duplicate manifest rejected PASS. Не GPU и не Rust build.
- Новый YAML проверен чтением и структурно, permission/pin check в main guard PASS; полноценный actionlint/YAML parser и реальное исполнение нового workflow ещё не подтверждены. Локальная сеть для raw GitHub недоступна, Rust локально не компилировался.
- Нет dispatch/delete-ref в коннекторе. Запуск владельцем; не выполнять лишнюю сборку кроме восстановления удалённого E008. Cache timing/save, Rust regression на новой инфраструктуре, hardware E008 и E009 pending. После первого run обновить STATUS/EXPERIMENTS/HANDOFF.
