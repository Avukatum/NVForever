# Аудит миграции 2026-12-12

База main `fce9db8de7e2ef1183c1b985dff66d01a98a804a`; legacy-opengl не меняется. Все 9 файлов из docs/legacy и AGENTS перенесены в неизменные blob snapshots; текущие файлы переформулированы, старые точки входа HANDOFF и BUILD-OPT-001 оставлены указателями. Исторический EXPERIMENTS разделён по заголовкам, не вручную переписан; точный порядок в снимке. Проверены явные checklist, приоритеты, GL-001..009 и восстановления, обязательная локализация/fullscreen, размер, кэш, тесты T0–T9, upstream UP-001..007. Статусы приведены к последнему подтверждённому E008 CI, hardware pending. Переоценка старых diagnostic PASS не означает визуальный PASS. Новые ID и приоритеты, не утверждённые владельцем, инженерная нормализация. Старый необязательный stock GL probe отменён как нерелевантный текущей диагностике, допускается восстановление при гипотезе. Подробности, не перенесённые в актуальные файлы, сохранены в архиве, который следует открывать адресно. Upstream docs, source и workflows вне области изменений. 

## Снимок (blob SHA)
- BUILD-OPT-001.md: 0f9ccb2a93d81275e8e726c5c9cd2b468b7f0dd5
- BUILD.md: 914cd23e8c770737448312e764c8795c7d5fde20
- EXPERIMENTS.md: 48f14b29e429057ff72aba14c5684b358aa10840
- HANDOFF.md: 4dad964a76774e89e6f3bea5e3e0331828beb6cb
- README.md: 4906ecd089c1d429195f4ae346315f8ec541f51c
- STATUS.md: 11875a9366ba8d93b3e0c0d7d1a356060836e2b0
- TECHNICAL.md: 16c2b035e82a90aa39ad5eb359f62d724024edc1
- TESTING.md: 4fbbf4a0c8388e9fb60b8f5b5fd8e8cd8d3ae018
- UPSTREAM_ISSUES.md: 0b25b9f2c4341f2e7daecede2b9163650a9c8c18
- AGENTS.md: 704cb6b24779dbf290b727c8fa36819d349b0361
