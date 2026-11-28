# Third-party components / Сторонние компоненты

RU: Лицензия Arc Apache-2.0 относится к оригинальному коду. Следующие компоненты имеют собственные условия. SDK и DLL не входят в Git; setup скачивает официальные пакеты в `.tools`. Полная инвентаризация зависимостей для распространяемого установщика относится к REL-001.

EN: Arc's Apache-2.0 license applies to original code. These components retain their own terms. SDKs and DLLs are not committed; setup downloads official packages into `.tools`. A complete dependency inventory for a distributable installer belongs to REL-001.

| Component | Version | License / Terms | Source |
|---|---|---|---|
| Open CASCADE Technology | 7.9.3 | LGPL-2.1 with OCCT exception; see `LICENSE_LGPL_21.txt` and `OCCT_LGPL_EXCEPTION.txt` in the SDK | [Tagged source and release](https://github.com/Open-Cascade-SAS/OCCT/releases/tag/V7_9_3) |
| oneTBB | 2021.13.0 | Apache-2.0; `LICENSE.txt` in the runtime archive | [Source](https://github.com/oneapi-src/oneTBB/tree/v2021.13.0) |
| jemalloc | Official OCCT 7.9.3 runtime bundle | BSD-style; `share/jemalloc/copyright` in the runtime archive | [Source](https://github.com/jemalloc/jemalloc) |
| eframe / egui / egui-wgpu | 0.33.3 | MIT OR Apache-2.0 | [Source](https://github.com/emilk/egui/tree/0.33.3) |
| wgpu | 27.0.1 | MIT OR Apache-2.0 | [Source](https://github.com/gfx-rs/wgpu) |
| lyon_tessellation | 1.0.23 | MIT OR Apache-2.0 | [Source](https://github.com/nical/lyon) |
| glam | 0.30.9 | MIT OR Apache-2.0 | [Source](https://github.com/bitshifter/glam-rs) |
| bytemuck | 1.24.0 | Zlib OR Apache-2.0 OR MIT | [Source](https://github.com/Lokathor/bytemuck) |
| cc | 1.2.49 | MIT OR Apache-2.0 | [Source](https://github.com/rust-lang/cc-rs) |

Rust dependencies, including transitive versions and checksums, are recorded in `Cargo.lock`. MSVC/Windows SDK are build prerequisites governed by Microsoft's terms. OCCT is dynamically linked; packaging must preserve its required notices and user replacement/relinking rights under its applicable license. No proprietary SDK is included.

Версии Rust-зависимостей и контрольные суммы, включая транзитивные, записаны в `Cargo.lock`. MSVC/Windows SDK — инструменты сборки на условиях Microsoft. OCCT подключён динамически; упаковка должна сохранять уведомления и права пользователя на замену/перелинковку по применимой лицензии. Закрытые SDK не включены.

## Pinned downloads / Закреплённые загрузки

Release base: `https://github.com/Open-Cascade-SAS/OCCT/releases/download/V7_9_3/`

| Archive | SHA-256 |
|---|---|
| `opencascade-7.9.3-vc14-64.zip` | `2a4f5e187992427674869e89477882d1ace4d67695d4b27173830d93f8cf11be` |
| `3rdparty-vc14-64.zip` | `f25be51af6160a2db74d19a4adc0c08728517822167b01459f8e775927a2a2f6` |

Only the oneTBB and jemalloc folders are extracted from the third-party bundle. Runtime lookup uses process-local PATH; setup does not change the user's global PATH or default Rust toolchain.

Из пакета сторонних компонентов извлекаются только oneTBB и jemalloc. PATH меняется только для процесса; setup не изменяет глобальный PATH или Rust toolchain по умолчанию.
