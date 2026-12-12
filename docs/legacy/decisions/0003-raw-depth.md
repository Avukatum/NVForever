# ADR-003: GL-009 — raw-only depth translation

Дата: 2026-12-12. Статус: реализовано, CI PASS, hardware pending.

Контекст: E007 alpha blend mesh pipeline, Naga 30.0.1 отвергает ImageLoad depth. Bevy 0.20.1 mesh_view_bindings.wesl binding20, prepass/utils, nif soft_fade и water depth readers. Отказ от soft intersection теряет эффект и не решает water. Float binding реальной depth texture без копии требует условных shader/layout изменений; color copy R32F требует нового target/bandwidth, reversed-Z/precision/MSAA/resize. Выбрана поправка backend, без дополнительной полной текстуры или render pass.

Решение: raw-only desktop GL D2/D2Array incl MSAA, float sampler, texelFetch(...).r; bounds policy сохраняется (0 только out-of-bounds); NEAREST/GL_NONE и sampler object 0 при samplerless. Explicit comparison переопределяет состояние. Cross-stage samplerless + explicit conservative linkage guard, может быть чрезмерным для query-only. Mixed/ES/Restrict/texture-as-argument не реализованы; Vulkan/SPIR-V и WESL не изменены. Для mixed в будущем два combined sampler/texture units с реальным depth resource и разными sampler objects, учесть limits. Не снимать старые GL guards по одному PASS.

Коммиты 74e372a7423220815cef32d34c0a3a9f2b3c14c4, 98a83ddc1fcd758b606411fe7f70035296515949. Проверки GLSL checked/unchecked 2D/array/MSAA, comparison-only, negative mixed/ES/Restrict, SPIR-V/glslangValidator в CI. Реальный GPU, water/soft fade, MSAA, Enhanced и Vulkan — отдельно. Если не работает, исследовать фактический shader/driver, не подставлять фиктивную глубину. [E008](../experiments/E008.md), [архивный TECHNICAL](../archive/2026-12-12-pre-reorg/TECHNICAL.md), [UP-007](../UPSTREAM_ISSUES.md).
