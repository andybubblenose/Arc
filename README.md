# Arc

[GitHub: andybubblenose/Arc](https://github.com/andybubblenose/Arc)

**RU:** Проект настольной среды для архитектурного и предметного проектирования: эскизы, точная B-rep/NURBS-геометрия, геометрические и аналитические узлы.

**EN:** A planned desktop environment for architectural and object design: sketches, exact B-rep/NURBS geometry, and geometric and analytical nodes.

> **Статус / Status:** подготовка проекта; исполняемого приложения, реализованного API и установщика пока нет. / Project preparation; no runnable application, implemented API, or installer yet.

## Первый этап / First milestone

Windows x64 · Rust + C++/Open CASCADE · wgpu · egui

- RU: 3D-среда с кубом 0,5 м, управлением в стиле SketchUp, визуальными стилями и размещением моделей.
- EN: A 3D viewport with a 0.5 m cube, SketchUp-style navigation, visual styles, and model placement.
- RU: Закрепляемый Ribbon, внутренний API инструментов, рулетка с привязкой к вершинам, OBJ/GLB Import и Export.
- EN: A dockable Ribbon, internal tool API, vertex-snapping tape measure, and OBJ/GLB Import and Export.
- RU: Сохранение проекта, Undo/Redo и настройки. 3DM, SKP, IFC, эскизы и узлы вводятся поэтапно.
- EN: Project saving, Undo/Redo, and settings. 3DM, SKP, IFC, sketches, and nodes arrive in later milestones.

## Документация / Documentation

| Документ / Document | Русский | English |
|---|---|---|
| Использование / Usage | [Руководство](docs/ru/user-guide.md) | [User guide](docs/en/user-guide.md) |
| API инструментов / Tool API | [Проект API](docs/ru/api.md) | [API design](docs/en/api.md) |
| Архитектура и разработка / Architecture and development | [Разработчику](docs/ru/developer-guide.md) | [Developer guide](docs/en/developer-guide.md) |
| Источники / References | [Исследование](docs/ru/research.md) | [Research](docs/en/research.md) |

[AGENTS.md](AGENTS.md) — правила разработки / development instructions.

[TASKS.md](TASKS.md) — задачи, зависимости и критерии приёмки / tasks, dependencies, and acceptance criteria.

## Разработка / Development

RU: Первая задача реализации — **ENV-001**. Она включает подготовку Rust/MSVC/CMake, проверку OCCT-связки и создание первого окна. Команды запуска будут опубликованы после появления работающей сборки. Новые требования добавляются в TASKS.md; спецификация не означает наличие функции.

EN: The first implementation task is **ENV-001**. It includes Rust/MSVC/CMake setup, validation of the OCCT bridge, and the first window. Launch commands will be published once a working build exists. Add new requirements to TASKS.md; a specification does not imply an implemented feature.

## Лицензия / License

RU: Оригинальные материалы проекта распространяются под [Apache-2.0](LICENSE). Сторонние компоненты имеют собственные лицензии; выбранные зависимости пока не включены в репозиторий. Arc не связан со SketchUp, Autodesk, Blender или McNeel.

EN: Original project materials are licensed under [Apache-2.0](LICENSE). Third-party components have their own licenses; proposed dependencies are not currently included in the repository. Arc is not affiliated with SketchUp, Autodesk, Blender, or McNeel.
