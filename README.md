# Hosts Editor

A convenient editor for the hosts file. Web interface on localhost, pure Python with no dependencies.

Two implementations in one repo: **Python** (`python/`) and **Rust** single-exe (`rust/` - prebuilt `.exe` in [Releases](https://github.com/AtomikSage/hosts-editor/releases)).

## Features

- table of entries: IP, host, comment, enable/disable (commenting out), delete, add;
- **profiles**: save the current hosts under a name ("home", "work") and switch with one click;
- automatic backup before every write + a "restore" button;
- DNS cache flush (ipconfig /flushdns);
- **auto-shutdown**: close the tab — the process exits on its own after ~15 seconds.

## Run - Python (`python/`)

Requires Python 3.10+. Double-click the `.py` file (or `Запуск.bat`) - the web UI opens at http://localhost:5022

## Run - Rust (`rust/`)

Download the `.exe` from [Releases](https://github.com/AtomikSage/hosts-editor/releases) and run it - the web UI opens at http://localhost:5025 (no console window, auto-shutdown when the tab is closed).

Build from source:

```powershell
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```

---

# Hosts Editor

Удобный редактор файла hosts. Веб-интерфейс на localhost, чистый Python без зависимостей.

Две реализации в одном репо: **Python** (`python/`) и **Rust** — один `.exe` (`rust/`, готовый файл в [Releases](https://github.com/AtomikSage/hosts-editor/releases)).

## Возможности

- таблица записей: IP, хост, комментарий, вкл/выкл (комментирование), удаление, добавление;
- **профили**: сохранить текущий hosts под именем («дом», «работа») и переключаться в один клик;
- автоматический бэкап перед каждой записью + кнопка «восстановить»;
- очистка кэша DNS (ipconfig /flushdns);
- **автовыключение**: закрыли вкладку — процесс сам завершается через ~15 секунд.

## Запуск — Python (`python/`)

Требуется Python 3.10+. Дважды кликните по `.py`-файлу (или `Запуск.bat`) — веб-интерфейс откроется на http://localhost:5022

## Запуск — Rust (`rust/`)

Скачайте `.exe` из [Releases](https://github.com/AtomikSage/hosts-editor/releases) и запустите — веб-интерфейс откроется на http://localhost:5025 (без консольного окна, авто-выключение при закрытии вкладки).

Сборка из исходников:

```powershell
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```
