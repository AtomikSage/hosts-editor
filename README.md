# Hosts Editor

A convenient editor for the hosts file. Web interface on localhost, pure Python with no dependencies.

## Features
- table of entries: IP, host, comment, enable/disable (commenting out), delete, add;
- **profiles**: save the current hosts under a name ("home", "work") and switch with one click;
- automatic backup before every write + a "restore" button;
- DNS cache flush (ipconfig /flushdns);
- **auto-shutdown**: close the tab — the process exits on its own after ~15 seconds.

## Run
`Запуск.bat` or double-click `hosts_editor.py` → http://localhost:5022. Writing requires running **as administrator** (without rights — view-only mode with a warning).

---

# Hosts Editor

Удобный редактор файла hosts. Веб-интерфейс на localhost, чистый Python без зависимостей.

## Возможности
- таблица записей: IP, хост, комментарий, вкл/выкл (комментирование), удаление, добавление;
- **профили**: сохранить текущий hosts под именем («дом», «работа») и переключаться в один клик;
- автоматический бэкап перед каждой записью + кнопка «восстановить»;
- очистка кэша DNS (ipconfig /flushdns);
- **автовыключение**: закрыли вкладку — процесс сам завершается через ~15 секунд.

## Запуск
`Запуск.bat` или двойной клик по `hosts_editor.py` → http://localhost:5022. Запись требует запуска **от имени администратора** (без прав — режим просмотра с предупреждением).
