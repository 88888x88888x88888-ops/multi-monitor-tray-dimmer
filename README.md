# Multi-Monitor Tray Dimmer

> **Language:** [English](#english) · [Русский](#русский)

---

## English

> Lightweight native Windows system-tray utility (Rust, ~640 KB with embedded icon, no console window, zero runtime dependencies) to smoothly dim and control brightness **per monitor or across all displays in sync** via a unified **Frosted Translucent Glass** tray flyout, mouse wheel over the tray icon, hardware DDC/CI, and global hotkeys.

### Screenshots (v1.2.6 — EN)

| Control Panel (Frosted Glass) | About |
| :---: | :---: |
| ![Flyout Panel EN](assets/screenshot-flyout-en.png) | ![About Panel EN](assets/screenshot-about-en.png) |

### Download

- **[Download latest release (.exe) — GitHub Releases](https://github.com/88888x88888x88888-ops/multi-monitor-tray-dimmer/releases/latest)**
- **More utilities & apps:** [88 / Apps Catalog](https://github.com/88888x88888x88888-ops/apps-catalog)

Just download `multi-monitor-tray-dimmer.exe` and run it — no installation required (portable).

### Features (v1.2.6)

- **Frosted Translucent Glass tray flyout:** smooth brightness sliders (`0%–100%`) for each display using Windows system numbering (`Monitor 1 (Primary)`, `Monitor 2`, …) with calm smoked-glass cards and a unified active indicator.
- **Configurable Night Mode (`0%–100%`, 1% step):** adjust the exact Night Mode percentage right in the flyout via `− / +` buttons (supports click-and-hold and mouse wheel) with instant saving to `config.ini`.
- **Tray icon mouse wheel control:** scroll the mouse wheel directly over the system-tray icon to adjust brightness without opening the panel.
- **Capture-safe dimming overlay:** hardware **DDC/CI** (where supported) combined with a smooth click-through overlay excluded from screen recording and screenshots (`WDA_EXCLUDEFROMCAPTURE` — OBS, Win+G, Discord/Zoom stay 100% clean).
- **Sleep & monitor wake recovery:** automatically restores saved overlay and DDC/CI brightness levels after PC sleep, display power-off, or display configuration changes.
- **Sync all displays:** toggle *"Sync all displays"* to collapse all sliders into a single master slider, or disable it to adjust each monitor independently.
- **Global hotkeys:**
  - `Ctrl + Alt + ↑ / ↓` — switch the active monitor (automatically turns off sync mode, highlights the active card, and shows a toast notification).
  - `Ctrl + Alt + ← / →` — decrease / increase brightness of the active monitor (or all monitors when sync is enabled) by `±10%`.
  - `Ctrl + Alt + D` — quick Night Mode toggle (configured `%` ↔ `100%`).
- **Single-instance guard & tray recovery:** only one instance runs at a time, and the tray icon automatically recovers if `explorer.exe` restarts.
- **`RU | EN` language switcher** with automatic Windows locale detection.
- **Launch with Windows:** built-in autostart checkbox right in the flyout.
- **One-click GitHub Releases updater** built into the panel.
- **About view** with hotkeys reference and GitHub link.
- **Persistent settings** (per-monitor brightness, night mode level, language, sync mode) saved in `%APPDATA%\multi-monitor-tray-dimmer\config.ini`.

### Build from source

```powershell
cargo test
cargo build --release
```

Output binary: `target\release\multi-monitor-tray-dimmer.exe`.

### Feedback & Other Projects

- Give this repository a `★ Star` to help others discover the utility.
- Explore our catalog of other free releases: [88888x88888x88888-ops/apps-catalog](https://github.com/88888x88888x88888-ops/apps-catalog)
- Found a bug or have a feature idea? Open an [Issue](https://github.com/88888x88888x88888-ops/multi-monitor-tray-dimmer/issues).

---

## Русский

> Нативная Windows-утилита в системном трее (Rust, ~640 КБ со встроенной иконкой, без консольного окна и сторонних зависимостей) для плавной регулировки яркости и затемнения **каждого монитора по отдельности или всех сразу** из панели в едином стиле **Frosted Translucent Glass** в трее, колёсиком мыши по значку в трее и по глобальным хоткеям.

### Скриншоты (v1.2.6 — RU)

| Панель управления (Frosted Glass) | Об утилите / About |
| :---: | :---: |
| ![Flyout Panel RU](assets/screenshot-flyout.png) | ![About Panel RU](assets/screenshot-about.png) |

### Скачать

- **[Скачать последнюю версию (.exe) — GitHub Releases](https://github.com/88888x88888x88888-ops/multi-monitor-tray-dimmer/releases/latest)**
- **Все наши утилиты и приложения:** [88 / Apps Catalog](https://github.com/88888x88888x88888-ops/apps-catalog)

Просто скачайте `multi-monitor-tray-dimmer.exe` и запустите — установка не требуется (portable).

### Возможности (v1.2.6)

- **Панель Frosted Translucent Glass в трее:** плавные ползунки яркости (`0%–100%`) для каждого монитора с системной нумерацией Windows (`Монитор 1 (Основной)`, `Монитор 2`, …) в единой спокойной тёмной гамме без визуального шума.
- **Настраиваемый «Ночной режим» (`0%–100%`, шаг 1%):** точный выбор процента ночного режима прямо в панели кнопками `− / +` (с поддержкой удержания и колёсика мыши) и мгновенным сохранением в `config.ini`.
- **Регулировка колёсиком мыши по значку в трее:** прокрутите колёсико над иконкой утилиты в трее, чтобы менять яркость без открытия панели.
- **Чистая запись экрана и скриншоты:** аппаратный **DDC/CI** (где поддерживается) + плавный некликабельный оверлей, исключённый из захвата экрана (`WDA_EXCLUDEFROMCAPTURE` — запись в OBS, Win+G, Discord/Zoom и скриншоты остаются на 100% чистыми).
- **Восстановление после сна мониторов и ПК:** автоматическое повторное применение сохранённых уровней оверлея и DDC/CI после выхода из сна, включения мониторов или смены конфигурации экранов.
- **Синхронизация экранов:** галочка «Синхронизация всех экранов» объединяет ползунки в один общий регулятор; при выключении каждый монитор настраивается независимо.
- **Глобальные хоткеи:**
  - `Ctrl + Alt + ↑ / ↓` — переключить активный монитор (автоматически снимает синхронизацию, подсвечивает активную карточку и показывает toast-подсказку).
  - `Ctrl + Alt + ← / →` — уменьшить / увеличить яркость активного монитора (или всех мониторов при включённой синхронизации) на `±10%`.
  - `Ctrl + Alt + D` — быстрый «Ночной режим» (выбранный `%` ↔ `100%`).
- **Защита от дублей и восстановление в трее:** одновременно работает только один экземпляр утилиты, а иконка автоматически возвращается в трей после перезапуска `explorer.exe`.
- **Переключение языка `RU | EN`** с автоопределением языка Windows.
- **Автозапуск с Windows:** галочка «Загружать с Windows» в панели управления.
- **Встроенная проверка и обновление с GitHub Releases** одной кнопкой.
- **Раздел «Об утилите / About»** с описанием возможностей и ссылкой на GitHub.
- **Сохранение настроек** (уровни яркости, процент ночного режима, язык, режим синхронизации) в `%APPDATA%\multi-monitor-tray-dimmer\config.ini`.

### Сборка из исходников

```powershell
cargo test
cargo build --release
```

Готовый исполняемый файл: `target\release\multi-monitor-tray-dimmer.exe`.

### Обратная связь и другие проекты

Утилита бесплатна и с открытым исходным кодом:

- Поставьте звезду (`★ Star`) этому репозиторию — это помогает другим пользователям найти утилиту.
- Загляните в наш общий каталог релизов: [88888x88888x88888-ops/apps-catalog](https://github.com/88888x88888x88888-ops/apps-catalog) ([Веб-витрина](https://88888x88888x88888-ops.github.io/apps-catalog/))
- Нашли баг или есть идея для новой функции? Создайте [Issue](https://github.com/88888x88888x88888-ops/multi-monitor-tray-dimmer/issues).
