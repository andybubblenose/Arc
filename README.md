# Arc

[GitHub: andybubblenose/Arc](https://github.com/andybubblenose/Arc)

**RU:** Проект настольной среды для архитектурного и предметного проектирования: эскизы, точная B-rep/NURBS-геометрия, геометрические и аналитические узлы.

**EN:** A planned desktop environment for architectural and object design: sketches, exact B-rep/NURBS geometry, and geometric and analytical nodes.

> **Статус / Status:** ранний Windows-прототип M1: точный куб/NURBS через OCCT, Wireframe, Hidden Line, Shading с рёбрами и камера на wgpu/egui. Инструменты моделирования, Ribbon, Import/Export и установщик ещё не реализованы. / Early Windows M1 prototype: exact OCCT cube/NURBS, Wireframe, Hidden Line, edge-overlay Shading, and a wgpu/egui camera. Modeling tools, Ribbon, Import/Export, and an installer are not implemented yet.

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

RU: Требования: Windows x64, rustup, MSVC C++ Build Tools и Windows 11 SDK. Первый setup скачивает закреплённые официальные пакеты OCCT 7.9.3 в исключённую из Git папку `.tools` и проверяет SHA-256. Он не меняет глобальный PATH и Rust toolchain.

EN: Requirements: Windows x64, rustup, MSVC C++ Build Tools, and the Windows 11 SDK. Initial setup downloads pinned official OCCT 7.9.3 packages into the Git-ignored `.tools` directory and verifies SHA-256. It does not change the global PATH or Rust toolchain.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup.ps1
.\run-arc.cmd
```

Проверки / Checks:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 fmt
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 clippy
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 test
```

RU: Детали сборки и текущие ограничения — в [руководстве разработчика](docs/ru/developer-guide.md). Новые требования добавляются в TASKS.md; спецификация не означает наличие функции.

EN: See the [developer guide](docs/en/developer-guide.md) for build details and current limits. Add new requirements to TASKS.md; a specification does not imply an implemented feature.

## Лицензия / License

RU: Оригинальные материалы проекта распространяются под [Apache-2.0](LICENSE). Сторонние компоненты имеют собственные лицензии, перечисленные в [THIRD_PARTY.md](THIRD_PARTY.md). Arc не связан со SketchUp, Autodesk, Blender или McNeel.

EN: Original project materials are licensed under [Apache-2.0](LICENSE). Third-party components retain the licenses listed in [THIRD_PARTY.md](THIRD_PARTY.md). Arc is not affiliated with SketchUp, Autodesk, Blender, or McNeel.
