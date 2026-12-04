# Kima Desktop

[![CI](https://github.com/anryru/kima-desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/anryru/kima-desktop/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/anryru/kima-desktop?sort=semver)](https://github.com/anryru/kima-desktop/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-lightgrey)](#установка)

[English version →](README.md)

**Клиент для [Kima Hub](https://github.com/Chevron7Locked/kima-hub), а не сам сервис.**
Kima Hub — это веб-приложение / self-hosted музыкальный сервер; этот репозиторий — только
оболочка для Windows/Linux, которая открывает его в отдельном окне. Если вам нужен сам
сервер, начните отсюда: <https://github.com/Chevron7Locked/kima-hub>.

Оболочка превращает веб-приложение в полноценное окно: свой или системный тайтлбар, трей,
единственный экземпляр, установщики. Адрес сайта **не** зашит в приложение — при первом запуске
его вводят вручную, он сохраняется локально, так что один и тот же бинарник подходит для любого
self-hosted веб-приложения.

Основная платформа — Windows (свой тайтлбар). Linux поддерживается как экспериментальный: там
окно остаётся с системной рамкой, потому что child-webview в WebKitGTK работают только на X11.

![Первый запуск](docs/setup-window.png)

## Возможности

- **Любой http(s) сайт** — адрес вводится при первом запуске, хранится в `settings.json`,
  меняется из меню трея.
- **Своё оформление в Windows** — тайтлбар 36 px без системной рамки: перетаскивание, двойной
  клик — развернуть, кнопка «в трей», «закрыть».
- **Системная рамка в Linux** — стандартный заголовок окна, при этом трей и окно адреса те же.
- **Трей** — показать/скрыть, изменить адрес, выход.
- **Один экземпляр** — повторный запуск просто показывает уже открытое окно.
- **Настоящий сайт, а не iframe** — cookies, вход, воспроизведение медиа и `window.open`
  работают как в браузере.
- **Изоляция** — у сайта нет доступа к Tauri IPC, а ссылки за пределы настроенного домена
  открываются в браузере по умолчанию.
- **Установщики** — MSI/NSIS в Windows, deb/AppImage в Linux; они же собираются в GitHub
  Actions по тегу.

## Установка

**Windows 10 (версия 1803 и новее) и Windows 11** — скачайте `.msi` или `-setup.exe` из последнего
релиза. WebView2 Runtime входит в состав этих версий Windows; если его нет (старые или урезанные
сборки), установщик скачает и поставит его сам — для этого нужен интернет. Для машин без сети
сначала поставьте Evergreen WebView2 Runtime вручную:
<https://developer.microsoft.com/microsoft-edge/webview2/>.

**Linux (экспериментально)** — скачайте `.deb` или `.AppImage` и запустите. Нужны WebKitGTK 4.1
и `libayatana-appindicator3` (в дистрибутивах обычно `libwebkit2gtk-4.1-0` и
`libayatana-appindicator3-1`).

При первом запуске приложение спросит адрес сайта.

## Смена адреса

Иконка в трее → **«Изменить адрес сайта…»**. Текущий адрес подставлен в поле. После сохранения
окно переходит на новый сайт; cookies и localStorage каждого сайта сохраняются.

## Сборка из исходников

Требования: Node.js 20+, Rust 1.88+ (edition 2024).

Windows:

```bash
npm install
npm run tauri dev     # разработка: локальные страницы отдаёт Vite, с HMR
npm run tauri build   # установщики в src-tauri/target/release/bundle
```

Linux (Ubuntu/Debian, свежий CI-образ — хороший ориентир):

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
npm install
npm run tauri build -- --bundles deb,appimage
```

## Как устроено

Два окна создаются один раз, при старте:

| Окно | Внутри | Когда показывается |
| --- | --- | --- |
| `main` | сайт, а в Windows ещё и локальная webview-тайтлбар | когда адрес уже сохранён |
| `setup` | локальная страница с формой адреса | первый запуск и «Изменить адрес» |

Создавать webview из команды IPC или обработчика меню нельзя — WebView2 на Windows
блокируется, поэтому команды только навигируют и переключают видимость окон.

Сайт загружается как обычный документ верхнего уровня (не в iframe) и работает как
веб-origin: права Tauri (`capabilities/`) выданы только локальным страницам тайтлбара и окна
адреса.

Настройки лежат в `%APPDATA%\com.anrylab.kima\settings.json` (Windows) и
`~/.config/com.anrylab.kima/settings.json` (Linux).

### Форки и ребрендинг

`com.anrylab.kima` — reverse-DNS идентификатор приложения от автора. Это не URL и не имеет
юридического смысла, но при ребрендинге его стоит поменять в
[`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) до публикации. Смена идентификатора
сбрасывает профиль WebView2/WebKit (сохранённые входы) и переносит `settings.json`, поэтому
делать это лучше до первого публичного релиза. Графика Kima Hub — сторонний брендинг,
заменяйте её по инструкции в [NOTICE.md](NOTICE.md).

## Ограничения

- Свой тайтлбар — только Windows; в Linux используется системная рамка.
- Linux-поддержка экспериментальная: CI её собирает и упаковывает, но Wayland и не-Ubuntu
  дистрибутивы не тестировались.
- Интерфейс на русском.
- Нет автообновления и автозапуска.

## Лицензия

Исходный код этой оболочки — MIT, см. [LICENSE](LICENSE).

Название и логотип **Kima Hub** (иконки приложения, трея и установщиков, знак в тайтлбаре,
скриншоты) принадлежат проекту Kima Hub и **не** покрываются этой лицензией — см.
[NOTICE.md](NOTICE.md). Если вы форкаете проект под другой сайт или не имеете права
использовать брендинг Kima Hub, замените графику.
