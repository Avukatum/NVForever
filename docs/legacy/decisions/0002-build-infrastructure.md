# ADR-002: единый workflow, две ветки и кэш

Дата: 2026-12-12. Статус: принято, оставшиеся проверки в BACKLOG.

Контекст: лишние CI на правках YAML, повторное скачивание и сборки, резервные ветки. Сообщение disabled workflows не доказано как квота. Варианты: workflow на каждый E, закреплённый SHA в YAML, единый manual dispatch с optional SHA. Выбран единый workflow main, exact source checkout из legacy-opengl, пустой input → разрешение HEAD один раз, manifest фиксирует source; явный SHA для воспроизводимости. Не полагаться на re-run с пустым input.

Кэш: Swatinem/rust-cache pinned (BUILD), immutable compatibility keys/fingerprints. actions/cache требует самостоятельных путей/очистки, sccache отдельного backend, incremental раздувает target. Сохранить locked release, j4, system linker, обе backends; не обещать ускорения до измерений. Не платные runners. Concurrency serial, cancel-in-progress false; не dispatch пачкой. Retention 7 дней.

Ветки: main/docs/controller + legacy-opengl/code. Старые E004 ca83e9e7857460abae63100ce49e00910ece94b8, E005 ca6089c7be7cd72b38e49e718ce340f310b88395, E006 2b333e128b5a38767c70984f29dbe76c6df21ddc, E007 b25740438f52c1ca6b6050238759dc29286479e5 проверены ancestors E008 и удалены владельцем как refs; SHA сохраняются в истории. ci/release/android manual, game-data-guard сохраняется. Восстановление исходных triggers обычным commit из родителей `4597ee869faeea94d4922a53b3b8648ba7278fe1` и `5fdf63d24cee33c5603bc2ba1d2c1d9eb3986779`. Не откатывать документацию/движок и не force push.

Доказательства и измерения — [E008](../experiments/E008.md), [исторический BUILD-OPT-001](../archive/2026-12-12-pre-reorg/BUILD-OPT-001.md). CI-001/002 открыты. Источники: https://github.com/Swatinem/rust-cache ; https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching ; https://doc.rust-lang.org/cargo/reference/profiles.html .
