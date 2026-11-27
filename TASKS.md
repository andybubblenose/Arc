# Arc — задачи / Tasks

RU: Единый реестр требований. ID постоянны; DONE ставится только после проверки результата. Первой задачей реализации является ENV-001. Таблицы сгруппированы по смыслу, а не являются строгим порядком исполнения. M0 — подготовка; M1 — первая рабочая версия; M2 — обмен и расширение; Future — будущие функции. Приоритет: P0 — текущая работа или блокер ближайших задач; P1 — обязательная часть M1; P2 — важное улучшение после основного рабочего цикла; P3 — отложенная функция или исследование.

EN: Single requirements ledger. IDs are permanent; DONE requires verified results. ENV-001 is the first implementation task. Tables are grouped by subsystem rather than strict execution order. M0 = preparation; M1 = first working version; M2 = exchange and extensions; Future = later capabilities. Priority: P0 = current work or a blocker for the next tasks; P1 = required M1 scope; P2 = important improvement after the main working loop; P3 = deferred capability or research.

Статусы / Statuses: `TODO` · `IN_PROGRESS` · `BLOCKED` · `DEFERRED` · `DONE`.

Сложность / Complexity: `S` малая / small, `M` средняя / medium, `L` большая / large, `XL` отдельный крупный этап / major milestone. Это относительная оценка, не срок / Relative effort, not a delivery estimate.

## Подготовка / Preparation

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| PREP-001 | P0 | M0 | DONE | S | RU: AGENTS.md, двуязычные задачи и руководства, README, Apache-2.0, .gitignore; ссылки и соответствие требований проверены. EN: Instructions, bilingual tasks/guides, README, Apache-2.0, .gitignore; links and requirement coverage verified. | — |
| PREP-002 | P0 | M0 | DONE | S | RU: Git main, коммит с подтверждённым авторством, публичный личный GitHub/Arc; URL проверен без входа, существующий репозиторий не перезаписан. EN: Git main, commit with verified authorship, public personal GitHub/Arc; URL verified without authentication, no existing repository overwritten. | PREP-001; вход / sign-in |

## 3D-среда и камера / 3D environment and camera

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| ENV-001 | P0 | M1 | DONE | L | RU: Первая задача: Windows-окно, точный куб 0,5 м, фон #D9D9D9, Orbit/Pan/Zoom/Focal Length/Fit All; подготовить Rust/MSVC/CMake и OCCT, проверить NURBS-поверхность, закрепить версии. EN: First task: Windows window, exact 0.5 m cube, #D9D9D9 background, Orbit/Pan/Zoom/Focal Length/Fit All; set up Rust/MSVC/CMake and OCCT, validate a NURBS surface, pin versions. | PREP-001 |
| CAM-001 | P0 | M1 | DONE | M | RU: Отделить действия камеры от кнопок; профиль SketchUp, выбор центра вращения, zoom к курсору, временная навигация не меняет активный инструмент. Проверить отсутствие рывка; сохранение состояния рулетки проверяется вместе с TOOL-001. EN: Separate camera actions from bindings; SketchUp profile, orbit pivot, cursor zoom, temporary navigation does not change the active tool. Verify no jump; Tape Measure state preservation is verified with TOOL-001. | ENV-001 |
| CAM-002 | P0 | M1 | DONE | M | RU: Перспектива/ортография, стандартные виды, фокус в мм и FOV, clipping; Fit All работает для пустой сцены и удалённых объектов. EN: Perspective/orthographic and standard views, focal length/FOV, clipping; Fit All handles empty scenes and distant objects. | CAM-001 |
| CAM-003 | P3 | M2 | DEFERRED | M | RU: Профили Revit/Blender/Rhino и переназначения; проверить кнопки, zoom и центр вращения по официальным руководствам. EN: Revit/Blender/Rhino profiles and rebinding; verify bindings, zoom, and orbit pivots against official guides. | CAM-001 |

## Ядро и документ / Kernel and document

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| CORE-001 | P0 | M1 | TODO | L | RU: Модель документа: ID, B-rep/NURBS или mesh, преобразования, материалы; f64/метры/Z-up, явный допуск. Документ независим от UI/GPU; пересчёт сетки не меняет исходную форму. EN: Document model: IDs, B-rep/NURBS or mesh, transforms, materials; f64/meters/Z-up, explicit tolerance. UI/GPU-independent document; retessellation preserves source shape. | ENV-001 |
| CORE-002 | P0 | M1 | TODO | M | RU: Команды документа и Undo/Redo: импорт, преобразование и удаление отменяются целиком; отменённый инструмент не оставляет изменений. EN: Document commands and Undo/Redo: import, transform, and deletion undo atomically; cancelled tools leave no changes. | CORE-001 |
| CORE-003 | P1 | M1 | TODO | L | RU: Версионируемый родной формат: New/Open/Save/Save As; сохранять геометрию, трансформации, материалы и камеру. Атомарная запись, проверка версии, предупреждение при закрытии несохранённого проекта. EN: Versioned native format: New/Open/Save/Save As; preserve geometry, transforms, materials, camera. Atomic writes, version checks, unsaved-close warning. | CORE-001, CORE-002 |
| OBJ-001 | P1 | M1 | TODO | M | RU: Выбор и размещение моделей: preview на рабочей плоскости, confirm/cancel, Move/Rotate/Scale с численным вводом, Delete. Один завершённый жест — одна команда Undo. EN: Model selection/placement: working-plane preview, confirm/cancel, numeric Move/Rotate/Scale, Delete. One completed gesture is one Undo command. | CORE-002, API-001 |

## Отображение и материалы / Rendering and materials

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| VIEW-001 | P0 | M1 | DONE | L | RU: Wireframe, Hidden Line и белый Shading с видимыми геометрическими рёбрами одинаковой экранной толщины. Для CAD-граней нет диагоналей триангуляции; поверхности не перекрывают половину собственного ребра; Hidden Line и Shading скрывают дальние рёбра, Wireframe их показывает. EN: Wireframe, Hidden Line, and white Shading with visible geometric edges of uniform screen-space width. No tessellation diagonals on CAD faces; surfaces do not cover half of their own edges; Hidden Line and Shading hide occluded edges while Wireframe shows them. | CORE-001 |
| VIEW-002 | P2 | M1 | TODO | M | RU: Настройки визуальных стилей: цвет и толщина рёбер для каждого стиля, цвет поверхности для Hidden Line и Shading, live preview, Reset Defaults и сохранение между запусками. Настройки влияют только на отображение, не на геометрию и материалы. EN: Visual-style settings: per-style edge color and width, surface color for Hidden Line and Shading, live preview, Reset Defaults, and persistence. Settings affect display only, not geometry or materials. | VIEW-001, UI-002 |
| MAT-001 | P1 | M1 | TODO | M | RU: Отдельный Materials-режим с базовым непрозрачным цветом, Default Object Color; отсутствие материала использует default. Shading остаётся белым. EN: Separate Materials mode with basic opaque color and Default Object Color; missing material uses default. Shading remains white. | VIEW-001 |
| MAT-002 | P3 | Future | DEFERRED | XL | RU: UV/текстуры, прозрачность, PBR, освещение и тени. Отложено: отдельный render pipeline и испытания; до реализации явно предупреждать о потерях обмена. EN: UV/textures, transparency, PBR, lighting and shadows. Deferred: substantial render pipeline and testing; report exchange losses until supported. | MAT-001 |

## API и инструменты / API and tools

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| API-001 | P0 | M1 | TODO | M | RU: Реестр, metadata, lifecycle, input, selection/snapping, preview, команды документа. Демонстрационный инструмент подключается без изменения кода Ribbon; UI не перехватывает viewport-ввод ошибочно. EN: Registry, metadata, lifecycle, input, selection/snapping, preview, document commands. Example tool registers without Ribbon code changes; UI and viewport input do not conflict. | CORE-001, CAM-001 |
| TOOL-001 | P0 | M1 | TODO | M | RU: Рулетка: две вершины, подсветка, отрезок, расстояние в метрах, Esc. Для CAD брать топологические вершины, для mesh — вершины исходной сетки, не добавленные тесселяцией точки. Проверить преобразования и перекрытие. EN: Tape Measure: two vertices, highlight, segment, distance in meters, Esc. CAD uses topological vertices; meshes use source vertices, not tessellation samples. Verify transforms and occlusion. | API-001, VIEW-001 |
| API-002 | P3 | Future | DEFERRED | L | RU: Внешние расширения, версия SDK, изоляция и совместимость. Не обещать стабильный Rust ABI на M1. EN: External extensions, SDK versioning, isolation and compatibility. No stable Rust ABI promise in M1. | API-001 |

## Import / Export

RU: Последовательность пользовательских инструментов: Tape Measure → Import → Export. Каждый адаптер сообщает возможности и потери; «поддержка формата» не означает сохранение всех свойств.

EN: User tool sequence: Tape Measure → Import → Export. Each adapter reports capabilities and losses; “format support” does not mean preservation of all properties.

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| IO-001 | P1 | M1 | TODO | M | RU: Реестр адаптеров, диагностика, единицы/оси, подготовка импорта без изменения сцены, атомарное применение, отчёт потерь, отмена длительной операции. EN: Adapter registry, diagnostics, units/axes, scene-independent import preparation, atomic application, loss report, long-operation cancellation. | CORE-002, API-001, TOOL-001 |
| IO-002 | P1 | M1 | TODO | L | RU: OBJ import/export: mesh, normals, OBJ/MTL diffuse color; выбор единиц (по умолчанию метры) и оси up (Z). Проверить многоугольники и относительные ссылки; текстуры не обещать. EN: OBJ import/export: mesh, normals, OBJ/MTL diffuse color; choose units (default meters) and up axis (Z). Test polygons and relative references; no texture support promise. | IO-001, MAT-001 |
| IO-003 | P1 | M1 | TODO | L | RU: GLB 2.0 import/export: статические mesh, иерархия/transform, normals, base color; Y-up ↔ Z-up, метры. Анимация, skinning, compression и неподдерживаемые required extensions — явная диагностика. EN: GLB 2.0 import/export: static meshes, hierarchy/transforms, normals, base color; Y-up ↔ Z-up, meters. Explicit diagnostics for animation, skinning, compression, unsupported required extensions. | IO-001, MAT-001 |
| IO-004 | P3 | M2 | DEFERRED | L | RU: 3DM через openNURBS: поэтапно curves/surfaces/B-rep/mesh, units, instances, colors; проверить преобразование trimmed surfaces в OCCT. EN: 3DM via openNURBS: staged curves/surfaces/B-rep/meshes, units, instances, colors; validate trimmed-surface conversion into OCCT. | IO-001; проверка SDK / SDK evaluation |
| IO-005 | P3 | M2 | BLOCKED | L | RU: SKP import/export после получения SDK и проверки условий; отдельно определить версии и сохранение components/materials. Блокер: SDK не получен, условия не проверены. EN: SKP import/export after SDK access and terms review; specify versions and component/material preservation. Blocked: SDK not obtained, terms not verified. | IO-001; SketchUp SDK |
| IO-006 | P3 | M2 | DEFERRED | L | RU: IFC импорт геометрии через IfcOpenShell: units, placements, GUID и базовые свойства; не заявлять полноценный BIM round trip. EN: IFC geometry import via IfcOpenShell: units, placements, GUIDs and basic properties; do not claim complete BIM round trips. | IO-001; SDK evaluation |
| IO-007 | P3 | Future | DEFERRED | XL | RU: IFC экспорт и BIM-обмен после модели сущностей, классов и связей; выбрать поддерживаемую схему и проверять внешним валидатором. EN: IFC export and BIM exchange after entity/class/relationship modeling; select a supported schema and validate externally. | IO-006, FUT-003 |

## Интерфейс / Interface

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| UI-001 | P1 | M1 | TODO | M | RU: Английский Ribbon из registry, drag docking к четырём краям внутри окна, горизонтальная/вертикальная компоновка, overflow и сохранение положения; проверить resize и DPI. EN: English registry-driven Ribbon, drag docking to four inner window edges, horizontal/vertical layout, overflow and persisted position; verify resize and DPI. | API-001 |
| UI-002 | P2 | M1 | TODO | S | RU: Settings: Default Object Color, Default Background Color, сброс и сохранение между запусками; изменения цветов видны сразу, присвоенные материалы не переписываются. EN: Settings: Default Object Color, Default Background Color, reset and persistence; changes are immediate without overwriting assigned materials. | UI-001, MAT-001 |
| UI-003 | P1 | M1 | TODO | M | RU: Status bar, подсказки/горячие клавиши, ошибки и progress/cancel; фокус текстового поля не запускает инструменты. EN: Status bar, hints/shortcuts, errors and progress/cancel; text-field focus does not trigger tools. | UI-001, IO-001 |

## Будущие функции / Future capabilities

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| FUT-001 | P3 | Future | DEFERRED | XL | RU: Согласовать sketch-based workflow; рабочие плоскости, эскизы, ограничения и операции NURBS. Выбрать готовый solver после определения сценариев. EN: Agree on sketch-based workflow; working planes, sketches, constraints, NURBS operations. Select an existing solver after defining scenarios. | CORE-001, API-001 |
| FUT-002 | P3 | Future | DEFERRED | XL | RU: Согласовать geometric/analyzing nodes: типы портов, граф зависимостей, ошибки, кеширование, отмена; первые примеры — площадь/объём, не инженерная сертификация. EN: Agree on geometric/analytical nodes: port types, dependency graph, errors, caching, cancellation; initial examples are area/volume, not engineering certification. | CORE-001, CORE-002 |
| FUT-003 | P3 | Future | DEFERRED | XL | RU: BIM-сущности, уровни, классификация и свойства; согласовать поведение перед реализацией. EN: BIM entities, levels, classification and properties; agree on behavior before implementation. | CORE-001 |

## Документация, качество и поставка / Documentation, quality and delivery

| ID | Приоритет / Priority | Этап / Stage | Статус / Status | Размер / Size | Задача и приёмка / Task and acceptance | Зависимости / Dependencies |
|---|---|---|---|---|---|---|
| DOC-001 | P1 | M1 | TODO | M | RU: Превратить спецификации в проверенные RU/EN руководства пользователя, API с собираемым примером и разработчика с командами сборки. EN: Turn specifications into verified RU/EN user guides, API docs with a compilable example, and developer build instructions. | соответствующие функции / relevant features |
| QA-001 | P0 | M1 | TODO | M | RU: CPU-тесты точности/transform/Undo/Save, файловые fixtures, smoke UI; ребро 0,5 м, диагональ √0,75 м, scaled cube, ошибки импорта без повреждения сцены. EN: CPU accuracy/transform/Undo/Save tests, format fixtures, UI smoke checks; 0.5 m edge, √0.75 m diagonal, scaled cube, failed import leaves scene intact. | добавлять вместе с функциями / alongside features |
| BUILD-001 | P1 | M1 | TODO | M | RU: Windows CI: fmt/clippy/test/build, закреплённые toolchain/OCCT и Cargo.lock; чистая сборка по документации. EN: Windows CI: fmt/clippy/test/build, pinned toolchain/OCCT and Cargo.lock; clean build follows documentation. | ENV-001 |
| REL-001 | P2 | M1 | TODO | M | RU: Windows-пакет, лицензии зависимостей/DLL, версия, лог ошибок, smoke на чистой машине и замеры viewport на фиксированном fixture с описанием оборудования. EN: Windows package, dependency/DLL licenses, version, error log, clean-machine smoke test and viewport benchmark using a fixed fixture with hardware documented. | QA-001, DOC-001, BUILD-001 |

## Журнал проверки / Verification log

RU: Записи добавляются после фактической проверки. Автоматические тесты дополняются по мере реализации; ручной UI smoke отмечается отдельно и не подменяется offscreen-проверкой.

EN: Add entries after actual verification. Automated tests grow with implementation; manual UI smoke is recorded separately and is not replaced by an offscreen check.

- 2026-11-27 — PREP-001: RU: проверены 11 Markdown-файлов, локальные ссылки, блоки кода, 33 уникальных ID и четыре пары RU/EN; официальный текст Apache-2.0 загружен. Все 14 оставленных внешних ссылок ответили HTTP 200; недоступный архивный источник OCCT удалён. EN: Checked 11 Markdown files, local links, code fences, 33 unique IDs and four RU/EN pairs; downloaded the official Apache-2.0 text. All 14 retained external links returned HTTP 200; removed the unavailable archived OCCT source.
- 2026-11-27 — PREP-002: RU: опубликован [andyfiredurf/Arc](https://github.com/andyfiredurf/Arc), ветка main. Анонимный GitHub API подтвердил публичность, Apache-2.0 и совпадение первого коммита 93f6e2e с локальным. Авторство подтверждённого аккаунта использует приватный noreply-адрес. EN: Published [andyfiredurf/Arc](https://github.com/andyfiredurf/Arc), branch main. Anonymous GitHub API confirmed public visibility, Apache-2.0 and the initial commit 93f6e2e matching local HEAD. Verified account authorship uses a private noreply address.
- 2026-11-27 — ENV-001: RU: закреплены Rust 1.100.0 MSVC, OCCT 7.9.3, egui 0.33.3 и wgpu 27.0.1/DirectX 12; собраны окно и Shading для точного куба и рациональной NURBS-поверхности. Пройдены 11 тестов, включая OCCT FFI, объём куба, picking, камеру и offscreen GPU render; fmt, clippy `-D warnings` и build проходят. Runtime smoke подтвердил OCCT 7.9.3, NVIDIA RTX 4050/Dx12 и первый кадр viewport 1280×696. EN: Pinned Rust 1.100.0 MSVC, OCCT 7.9.3, egui 0.33.3, and wgpu 27.0.1/DirectX 12; built the window and Shading for an exact cube and rational NURBS surface. Eleven tests pass, including OCCT FFI, cube volume, picking, camera, and offscreen GPU rendering; fmt, clippy `-D warnings`, and build pass. Runtime smoke confirmed OCCT 7.9.3, NVIDIA RTX 4050/Dx12, and the first 1280×696 viewport frame.
- 2026-11-27 — CAM-001, VIEW-001: RU: действия камеры отделены от профиля ввода; тестами подтверждены zoom к курсору, отсутствие рывка при выборе pivot и сохранение активного инструмента после временной навигации. Из топологии OCCT извлекаются отдельные линии рёбер: куб даёт 12 рёбер без диагоналей триангуляции. Offscreen GPU smoke отрисовал Wireframe, Hidden Line и Shading с рёбрами для куба и NURBS. Все 11 тестов, fmt, clippy `-D warnings` и build проходят. EN: Camera actions are separated from the input profile; tests cover cursor zoom, no pivot jump, and preservation of the active tool after temporary navigation. Separate edge lines are extracted from OCCT topology: the cube yields 12 edges without tessellation diagonals. The offscreen GPU smoke rendered Wireframe, Hidden Line, and edge-overlay Shading for both cube and NURBS. All 11 tests, fmt, clippy `-D warnings`, and build pass.
- 2026-11-27 — VIEW-001 follow-up: RU: аппаратные линии заменены экранными полосами из треугольников шириной 1,5 пикселя с малым depth-offset. Это сохраняет одинаковый вес рёбер и не позволяет поверхности закрывать половину компланарной линии; Hidden Line и Shading продолжают проверять перекрытие по depth buffer. GPU smoke проходит для трёх стилей, куба и NURBS. EN: Hardware lines were replaced with 1.5-pixel screen-space triangle strips with a small depth offset. This keeps edge weight uniform and prevents a surface from covering half of a coplanar line; Hidden Line and Shading still use the depth buffer for occlusion. The GPU smoke passes for all three styles on cube and NURBS.
- 2026-11-27 — CAM-002: RU: добавлены стандартные виды Top/Front/Right/Iso без неявной смены Perspective/Orthographic, корректный up-vector для вида сверху и безопасный Fit All для пустых и удалённых сцен. Все 13 тестов проходят, включая конечность матриц, кадрирование и сохранение типа проекции. EN: Added Top/Front/Right/Iso views without implicitly changing Perspective/Orthographic, a correct up vector for the top view, and safe Fit All behavior for empty and distant scenes. All 13 tests pass, including matrix finiteness, framing, and projection-mode preservation.
