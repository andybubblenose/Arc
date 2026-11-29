# Arc

[GitHub: andybubblenose/Arc](https://github.com/andybubblenose/Arc)

## English

Arc is a desktop environment for architectural and object design using sketches, exact B-rep/NURBS geometry, and future geometric and analytical nodes.

> **Status:** early Windows M1 prototype. It currently includes a UI/GPU-independent source document with Undo/Redo commands, a registry-driven Tape Measure with source-vertex snapping, the English application Menu, persistent SketchUp-inspired customizable Toolbar foundations with compact four-edge docking, a contextual status bar with Measurements, an exact OCCT cube/NURBS test surface, Wireframe, Hidden Line, smooth Shading, Flat Shading, visible edge overlays, standard views, and a wgpu/egui camera. Most Menu backends, dockable Panels, modeling tools, Import/Export, and an installer are not implemented yet.

### First milestone

Windows x64 · Rust + C++/Open CASCADE · wgpu · egui

- A 3D viewport with a 0.5 m cube, SketchUp-style navigation, visual styles, and model placement.
- An English Menu, registry-driven customizable Toolbars, left/right dockable Panels, internal tool API, vertex-snapping Tape Measure, and OBJ/GLB Import and Export.
- Project saving, Undo/Redo, and settings. 3DM, SKP, IFC, sketches, and nodes arrive in later milestones.

### Documentation

| Document | Link |
|---|---|
| Usage | [User guide](docs/en/user-guide.md) |
| Tool API | [API design](docs/en/api.md) |
| Architecture and development | [Developer guide](docs/en/developer-guide.md) |
| References | [Research](docs/en/research.md) |

[AGENTS.md](AGENTS.md) contains the development instructions. [TASKS.md](TASKS.md) is the task, dependency, priority, and acceptance ledger.

### Development

Requirements: Windows x64, rustup, MSVC C++ Build Tools, and the Windows 11 SDK. Initial setup downloads pinned official OCCT 7.9.3 packages into the Git-ignored `.tools` directory and verifies SHA-256. It does not change the global PATH or Rust toolchain.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup.ps1
.\run-arc.cmd
```

Checks:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 fmt
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 clippy
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 test
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 build
```

See the [developer guide](docs/en/developer-guide.md) for build details and current limitations. Add new requirements to [TASKS.md](TASKS.md); a specification does not imply that a feature is already implemented.

### License

Original project materials are licensed under [Apache-2.0](LICENSE). Third-party components retain the licenses listed in [THIRD_PARTY.md](THIRD_PARTY.md). Arc is not affiliated with SketchUp, Autodesk, Blender, or McNeel.

---

## Русский

Arc — настольная среда для архитектурного и предметного проектирования на основе эскизов, точной B-rep/NURBS-геометрии и будущих геометрических и аналитических узлов.

> **Статус:** ранний Windows-прототип M1. Сейчас реализованы независимый от UI/GPU исходный документ с командами Undo/Redo, registry-driven рулетка с привязкой к исходным вершинам, основы английского Menu, сохраняемых настраиваемых Toolbars по референсу SketchUp с компактным docking к четырём краям и контекстного status bar с Measurements, точный куб и тестовая NURBS-поверхность через OCCT, Wireframe, Hidden Line, smooth Shading, Flat Shading, видимые рёбра, стандартные виды и камера на wgpu/egui. Большинство backend-команд Menu, закрепляемые Panels, инструменты моделирования, Import/Export и установщик ещё не реализованы.

### Первый этап

Windows x64 · Rust + C++/Open CASCADE · wgpu · egui

- 3D-среда с кубом 0,5 м, управлением в стиле SketchUp, визуальными стилями и размещением моделей.
- Английское Menu, registry-driven настраиваемые Toolbars, Panels с docking слева/справа, внутренний API инструментов, рулетка с привязкой к вершинам, OBJ/GLB Import и Export.
- Сохранение проекта, Undo/Redo и настройки. 3DM, SKP, IFC, эскизы и узлы вводятся поэтапно.

### Документация

| Документ | Ссылка |
|---|---|
| Использование | [Руководство](docs/ru/user-guide.md) |
| API инструментов | [Проект API](docs/ru/api.md) |
| Архитектура и разработка | [Руководство разработчика](docs/ru/developer-guide.md) |
| Источники | [Исследование](docs/ru/research.md) |

[AGENTS.md](AGENTS.md) содержит правила разработки. [TASKS.md](TASKS.md) — реестр задач, зависимостей, приоритетов и критериев приёмки.

### Разработка

Требования: Windows x64, rustup, MSVC C++ Build Tools и Windows 11 SDK. Первый setup скачивает закреплённые официальные пакеты OCCT 7.9.3 в исключённую из Git папку `.tools` и проверяет SHA-256. Он не меняет глобальный PATH и Rust toolchain.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup.ps1
.\run-arc.cmd
```

Проверки:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 fmt
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 clippy
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 test
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 build
```

Детали сборки и текущие ограничения описаны в [руководстве разработчика](docs/ru/developer-guide.md). Новые требования добавляются в [TASKS.md](TASKS.md); наличие спецификации не означает, что функция уже реализована.

### Лицензия

Оригинальные материалы проекта распространяются под [Apache-2.0](LICENSE). Сторонние компоненты имеют собственные лицензии, перечисленные в [THIRD_PARTY.md](THIRD_PARTY.md). Arc не связан со SketchUp, Autodesk, Blender или McNeel.
