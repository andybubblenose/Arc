# Arc — инструкции разработчику / Developer instructions

## Продукт / Product

- RU: Arc — настольная среда архитектурного и предметного проектирования на основе эскизов, точной B-rep/NURBS-геометрии и будущих геометрических и аналитических узлов. Первая платформа — Windows x64. В репозитории есть ранний запускаемый прототип ENV-001; остальные функции определены спецификацией и задачами.
- EN: Arc is a desktop environment for architectural and object design using sketches, exact B-rep/NURBS geometry, and future geometric and analytical nodes. Windows x64 is the first platform. The repository contains an early runnable ENV-001 prototype; remaining capabilities are specified in the documentation and tasks.
- RU: Ближайший этап реализации: 3D-среда, камера, размещение моделей, визуальные стили, API инструментов, рулетка и обмен OBJ/GLB. Не подменять этот этап разработкой полноценного BIM-комплекса или аналога Grasshopper.
- EN: The next implementation milestone covers a 3D viewport, camera, model placement, visual styles, tool API, tape measure, and OBJ/GLB exchange. Do not expand it into a complete BIM suite or Grasshopper equivalent.

## Источники требований и процесс / Requirements and workflow

- RU: Перед изменениями прочитать этот файл, TASKS.md и относящуюся к задаче документацию. Согласованные уточнения из чата переносить в задачи и спецификацию. При существенном изменении объёма объяснять последствия пользователю.
- EN: Read this file, TASKS.md, and relevant documentation before changes. Incorporate agreed chat refinements into tasks and specifications. Explain the consequences of material scope changes.
- RU: TASKS.md — единый реестр на английском языке. Сохранять ID; статусы TODO, IN_PROGRESS, BLOCKED, DEFERRED, DONE и приоритеты P0–P3. DONE означает выполненные критерии приёмки и записанную проверку, а не наличие заготовки.
- EN: TASKS.md is the single English-language ledger. Preserve IDs; use TODO, IN_PROGRESS, BLOCKED, DEFERRED, DONE and priorities P0–P3. DONE requires satisfied acceptance criteria and recorded verification, not merely a placeholder.
- RU: Пользователь определяет поведение продукта; разработчик предлагает техническое решение, объясняя преимущества, недостатки и существенные ограничения простыми словами. Не требовать от пользователя выбора деталей реализации.
- EN: The user defines product behavior; the developer proposes technical solutions and explains benefits, drawbacks, and material limits plainly. Do not require the user to select implementation details.

## Архитектура / Architecture

- RU: Основной стек: Rust + Open CASCADE (OCCT) через узкий C++-адаптер, wgpu и egui. Использовать готовые библиотеки; не писать собственное CAD-ядро. Подтвердить сборку и совместимость прототипом ENV-001; версии закрепить после этой проверки.
- EN: Baseline stack: Rust + Open CASCADE (OCCT) through a narrow C++ adapter, wgpu, and egui. Reuse existing libraries; do not build a CAD kernel. Validate build and interoperability in ENV-001; pin versions after that check.
- RU: Разделять документ, геометрию, отображение, камеру/ввод, инструменты, UI и файловые адаптеры. Документ и геометрия не зависят от UI/GPU. Будущие узлы используют те же команды документа, что и инструменты.
- EN: Separate document, geometry, rendering, camera/input, tools, UI, and format adapters. Document and geometry must not depend on UI/GPU. Future nodes use the same document commands as tools.
- RU: B-rep/NURBS и импортированные сетки — разные типы геометрии. Триангуляция — производный кэш для отображения, а не источник точных CAD-данных. Аналитические плоскости допустимы; не переводить всё принудительно в NURBS.
- EN: B-rep/NURBS and imported meshes are distinct geometry types. Tessellation is a derived rendering cache, not authoritative CAD data. Analytical planes are valid; do not force every surface into NURBS.
- RU: Мировые расчёты — f64, метры, правая система координат, Z вверх. Преобразования объектов учитываются при измерении и экспорте. Допуски задаются отдельно от округления UI. На границе форматов явно преобразовывать единицы и оси.
- EN: World calculations use f64, meters, a right-handed coordinate system, and Z up. Measurements and exports account for object transforms. Geometry tolerance is separate from UI rounding. Convert units and axes explicitly at format boundaries.
- RU: Изолировать unsafe и FFI. C++-исключения не пересекают границу Rust; передавать ошибки явно, документировать владение и освобождение объектов. Длительные операции не блокируют UI.
- EN: Isolate unsafe code and FFI. C++ exceptions must not cross into Rust; return explicit errors and document ownership and destruction. Long operations must not block the UI.
- RU: На первом этапе API — внутренние Rust-интерфейсы без обещания стабильного ABI. Инструменты регистрируются через метаданные, а не через индивидуальные ветви кода Ribbon.
- EN: Initially the API consists of internal Rust interfaces, with no stable ABI promise. Register tools through metadata instead of tool-specific Ribbon branches.

## Поведение по умолчанию / Defaults

- RU: Новый проект: куб 0,5 м, основание на Z=0, центр основания в начале координат; белый объект (#FFFFFF), фон #D9D9D9, перспективный вид и профиль SketchUp. Ribbon закрепляется внутри окна у любой из четырёх сторон.
- EN: New project: a 0.5 m cube with its base on Z=0 and base center at the origin; white object (#FFFFFF), #D9D9D9 background, perspective view, and SketchUp navigation profile. The Ribbon docks inside any of the four window edges.
- RU: Wireframe показывает все рёбра, Hidden Line скрывает перекрытые рёбра, Shading показывает белые затенённые поверхности и видимые геометрические рёбра. Вес геометрических линий одинаков в экранных единицах; поверхность не должна перекрывать половину собственного ребра. Цвета материалов видны в отдельном режиме Materials. Настройка цвета не меняет геометрию и назначенные материалы.
- EN: Wireframe shows all edges, Hidden Line hides occluded edges, and Shading shows white shaded surfaces with visible geometric edges. Geometric line weight is uniform in screen space; a surface must not cover half of its own edge. Material colors appear in a separate Materials mode. Display settings do not change geometry or assigned materials.
- RU: Полный интерфейс приложения и TASKS.md — на английском. Идентификаторы кода/API — английские. Руководства поддерживать в docs/ru и docs/en; AGENTS.md и README.md — двуязычные, с одинаковым смыслом.
- EN: All application UI and TASKS.md are English. Code/API identifiers are English. Maintain guides in docs/ru and docs/en; AGENTS.md and README.md are bilingual with equivalent meaning.

## Проверка и поставка / Verification and delivery

- RU: Проверять измерения и преобразования независимо от рендера, повторный импорт масштаба/осей, Save/Open, Undo/Redo, отмену инструментов и ошибки файлов. Проверки выбирать по риску изменения; документацию проверять на ссылки и согласованность, не создавать фиктивные тесты.
- EN: Test measurements and transforms independently of rendering, scale/axis round trips, Save/Open, Undo/Redo, tool cancellation, and file errors. Match checks to change risk; validate documentation links and consistency rather than inventing tests.
- RU: Для Cargo workspace выполнять через `scripts/arc.ps1`: `fmt`, `clippy`, `test`, `build`. Эквивалентные команды — cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace и cargo build --workspace. Скрипт подготавливает локальные пути MSVC/OCCT/TBB/jemalloc без изменения глобального PATH.
- EN: For the Cargo workspace, run `fmt`, `clippy`, `test`, and `build` through `scripts/arc.ps1`. Equivalent commands are cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, and cargo build --workspace. The script sets process-local MSVC/OCCT/TBB/jemalloc paths without changing global PATH.
- RU: После изменения функции обновлять обе версии руководства и TASKS.md. В отчёте указывать результат, выполненные проверки и оставшиеся ограничения. Не описывать запланированное как работающее.
- EN: Update both guide languages and TASKS.md after behavior changes. Report outcomes, checks performed, and remaining limits. Do not present planned features as implemented.
- RU: Лицензия собственного кода — Apache-2.0; сторонние зависимости сохраняют свои условия. Проверять лицензии и распространение SDK/DLL до включения в поставку. Не коммитить ключи, токены, локальные настройки, чужие закрытые модели и бинарные SDK.
- EN: Original code is Apache-2.0; third-party dependencies retain their terms. Check SDK/DLL licensing and redistribution before shipping. Never commit keys, tokens, local settings, third-party private models, or binary SDKs.
- RU: Не перезаписывать существующий удалённый репозиторий и не выполнять force-push без явного согласования. Использовать подтверждённый аккаунт пользователя и приватный адрес GitHub для авторства коммитов.
- EN: Do not overwrite an existing remote repository or force-push without explicit agreement. Use the user's verified account and GitHub private email for commit authorship.
