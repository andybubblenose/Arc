# Технологии и управление: исследование

[English](../en/research.md) · [Главная](../../README.md)

Даты исследования: 2026-11-27 — 2026-11-29. Это документ выбора направления; версии SDK, условия доступа и лицензии повторно проверяются при интеграции.

## Навигация в Windows

MMB — средняя кнопка, RMB — правая. Таблица описывает базовое управление; настройки, проекция и контекст приложения могут менять поведение.

| Программа | Orbit | Pan | Zoom и особенности |
|---|---|---|---|
| [SketchUp](https://help.sketchup.com/en/sketchup/viewing-model) | MMB, O | Shift во время Orbit; MMB+LMB; H | Колесо к указателю; Z drag — из центра; Shift+Z — Extents; Shift+Zoom drag меняет FOV, доступен ввод градусов/мм |
| [Revit](https://help.autodesk.com/cloudhelp/2026/ENU/RevitLT-DocumentPresent/files/GUID-A3F4A7B5-225F-46D2-99D3-4C9771282DCA.htm) | Shift+MMB в 3D | MMB | Колесо к указателю; вращение вокруг выделения, иначе вокруг геометрии модели |
| [Blender](https://docs.blender.org/manual/en/5.0/editors/3dview/navigate/navigation.html) | MMB | Shift+MMB | Колесо/Ctrl+MMB; точка интереса, опции turntable/trackball; профиль нельзя свести только к перестановке кнопок |
| [Rhino](https://docs.mcneel.com/rhino/6/usersguide/en-us/html/ch-04_navigatingviewports.htm) | RMB в перспективе | Shift+RMB в перспективе, RMB в parallel | Колесо или Ctrl+RMB; особенности параллельной проекции учитывать отдельно |

Архивный источник Rhino может перемещаться; актуальная точка входа — [Rhino 8 Pan](https://docs.mcneel.com/rhino/8/help/en-us/commands/pan.htm). Для разработки профиля сверять текущую Windows-версию. Arc начинает с документированного SketchUp-подобного поведения, а не заявляет полную совместимость с каждой программой.

## Геометрия и интерфейс

- [Open CASCADE](https://github.com/Open-Cascade-SAS/OCCT): B-rep, NURBS, тесселяция и геометрические алгоритмы. Выбор Arc: основное ядро через C++-границу; проверка конкретного релиза обязательна.
- [Truck](https://github.com/ricosjp/truck): Rust CAD kernel, кандидат для сравнения. Наш выбор OCCT обусловлен задачами точного CAD и дальнейших интеграций; это архитектурное решение, а не результат сравнительного benchmark.
- [wgpu](https://github.com/gfx-rs/wgpu): графический API, не CAD-движок. [egui](https://github.com/emilk/egui): UI на Rust; готовая специализированная система архитектурных Toolbars не предполагается.

## Компоновка настольного интерфейса

- Официальная документация [SketchUp Toolbar Management](https://help.sketchup.com/en/sketchup/toolbars) описывает группировку инструментов по назначению, управление видимостью и reset, а также настройки screen tips и large/small icons. Официальная документация [LayOut toolbar customization](https://help.sketchup.com/en/layout/customizing-toolbars-and-menus) описывает Windows-подобные вкладки Toolbars/Commands/Options, New/Rename/Delete/Reset, добавление команд перетаскиванием и небольшой серый move handle. Arc использует эти принципы взаимодействия, компактные общие dock-ряды и настройки внешнего вида, не копируя ресурсы SketchUp.
- Согласованные отличия Arc сохраняются: Main Toolbar остаётся неизменяемым registry catalog, пользовательские панели закрепляются у всех четырёх сторон, а перенос из Main копирует ссылку на инструмент. В актуальной документации SketchUp обычные панели закрепляются сверху/снизу, а Large Tool Set — сбоку; четыре стороны Arc являются требованием продукта, а не заявлением о полной совместимости.
- Официальное руководство Microsoft по [Command Bar](https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar) рекомендует компактный ряд команд с иконками, separators для смысловых групп, стабильное расположение повторяющихся действий, векторные основные иконки 20 px и overflow в узком окне. Arc применяет подходящие для настольного CAD принципы: glyph размером 18–22 логических пикселя внутри одинаковых кнопок 28/34 пикселя, постоянную группировку и названия в подсказках. Для пользовательских Toolbars сохраняется прокрутка overflow, чтобы не менять заданный пользователем порядок.
- [`egui-phosphor`](https://github.com/amperl/egui-phosphor) — готовый адаптер icon font для egui. Версия 0.11.0 совместима с egui 0.33, лицензируется по MIT OR Apache-2.0 и включает Phosphor Icons под MIT. Arc использует вариант Regular через единый mapper; descriptors инструментов сохраняют стабильные смысловые имена иконок, а неизвестный инструмент расширения получает безопасную общую пиктограмму.

- egui 0.33.3 уже содержит [`MenuBar`](https://docs.rs/egui/0.33.3/egui/containers/menu/struct.MenuBar.html), предназначенный для верхней панели. Для File/Edit/Toolbars/Panels/Help следует использовать его, не добавляя ещё один framework меню.
- Официальный [пример drag-and-drop в egui](https://github.com/emilk/egui/blob/0.33.3/crates/egui_demo_lib/src/demo/drag_and_drop.rs) показывает drop zones, draggable sources, preview позиции вставки, изменение порядка и перенос между списками. Эти примитивы подходят для упорядоченных пользовательских Toolbars, но Arc сам отвечает за сохраняемый `ToolbarLayout`, неизменяемость Main Toolbar, удаление при сбросе снаружи, docking к четырём сторонам и одинаковый квадратный размер. Среди проверенных crates нет решения, которое реализует это целиком без подмены модели реестра инструментов Arc.
- [`egui_dock`](https://github.com/anhosh/egui_dock) поддерживает docking вкладок, split, resize, отделяемые окна и сериализацию состояния. Официальный [changelog](https://github.com/anhosh/egui_dock/blob/main/CHANGELOG.md#egui_dock-0180---20251031) подтверждает, что версия 0.18.0 рассчитана на egui 0.33, используемый Arc. Это предпочтительный кандидат для прототипа Panels, но не для Toolbars. `AllowedSplits` ограничивает направление split, однако сам по себе не выражает правило «только внешняя левая/правая граница приложения», поэтому до закрепления зависимости нужны две явные боковые зоны Arc, проверка раскладки и тесты переноса между зонами.
- [`egui_tiles`](https://github.com/rerun-io/egui_tiles) — гибкая альтернативная библиотека иерархической компоновки; её [релиз 0.14](https://github.com/rerun-io/egui_crates/releases/tag/egui_tiles-v0.14.0) рассчитан на egui 0.33. Она не выбрана: Arc нужны ограниченные боковые Panels, а не универсальная раскладка редактора; две docking-библиотеки увеличили бы сложность состояния и миграций.

Решение: использовать встроенные Menu и drag-and-drop egui для Menu/Toolbars, а закреплённый `egui_dock` 0.18.0 — только внутри двух боковых host-зон Panels, которыми владеет Arc. Прототип прошёл тесты модели, persistence и восстановления ошибочной раскладки. В каждой зоне разрешены tabs, floating-окна и внутренние splits сверху/снизу; docking приложения сверху, снизу и в центре структурно недоступен. Команды приложения, metadata инструментов, раскладка Toolbars, регистрация Panels и раскладка Panels остаются раздельными моделями. Для прямого drag между двумя независимыми host-зонами ещё нужен мост Arc; пока сторону можно явно выбрать в Edit Panels.

## Решение для отображения рёбер

- [Hidden Line Removal в OCCT](https://github.com/Open-Cascade-SAS/OCCT/blob/master/dox/user_guides/modeling_algos/modeling_algos.md#hidden-line-removal) содержит точный и полигональный алгоритмы. Для интерактивных видимых интервалов Arc использует `HLRBRep_PolyAlgo`; точный `HLRBRep_Algo` остаётся вариантом для будущих чертежей и экспорта.
- [`lyon_tessellation::StrokeTessellator`](https://docs.rs/lyon_tessellation/latest/lyon_tessellation/struct.StrokeTessellator.html) превращает пути в полосы треугольников и поддерживает толщину, окончания, стыки и допуск. Arc применяет его после проецирования камерой, поэтому вес задаётся в экранных пикселях.
- Официальный устаревший [пример линий wgpu с MSAA](https://github.com/gfx-rs/wgpu-rs/blob/master/examples/msaa-line/main.rs) подтверждает простой вариант `LineList` + MSAA. Он не даёт переносимой настраиваемой толщины, поэтому native lines остаются для сетки, но не для геометрических рёбер.

Эта комбинация заменяет экспериментальные depth bias и выборку depth texture. Недостаток — CPU-расчёт HLR при изменении камеры; до заявлений о работе с крупными моделями нужны кеширование и отменяемый фоновый пересчёт.

## Форматы

- [openNURBS](https://developer.rhino3d.com/guides/opennurbs/what-is-opennurbs/) читает/пишет 3DM. В официальных ограничениях перечислены отсутствующие пересечения, meshing, boolean и другие операции. Нельзя использовать его как замену OCCT.
- [SketchUp SDK](https://extensions.sketchup.com/sketchup-sdk): на момент исследования публичная загрузка недоступна, предлагается запросить доступ. [C API](https://extensions.sketchup.com/developers/sketchup_c_api/sketchup/index.html) требует поставки соответствующих DLL на Windows. Наличие документации не означает разрешения на распространение SDK.
- [IfcOpenShell geometry processing](https://docs.ifcopenshell.org/ifcopenshell-python/geometry_processing.html): готовая обработка IFC-геометрии; BIM-семантика и корректный экспорт требуют отдельной модели данных Arc.
- [glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html): система координат правая, Y-up, линейные размеры в метрах. Arc должен явно преобразовывать оси при GLB-обмене.
- OBJ и GLB на M1 — обмен полигональными данными. Возможности, ограничения и потери должны проверяться fixtures, а не определяться одним расширением файла.

## Рациональные границы

Не разрабатывать своё CAD-ядро, не объединять точную геометрию с render mesh, не обещать полноценный IFC round trip без BIM-модели. Не включать фотореализм и внешний plugin runtime в первый этап. Начать с проверяемого цикла: открыть сцену → разместить модель → измерить → сохранить → открыть снова. Для будущих эскизов/узлов сохранить общие команды и геометрические сервисы; поведение и solver выбрать после согласования сценариев.
