<div align="center">

<img src="docs/logo.png" alt="Kubiko" width="128" />

# Kubiko

**Маленькая, быстрая и добрая блок-головоломка.**<br>
Проиграть нельзя, и всё по-честному.<br>
<i>A small, fast and forgiving open-source block puzzle written in Rust.</i>

<a href="https://t.me/PlayKubiko_bot"><img alt="Играть в Telegram" height="56" src="docs/buttons/play.svg"></a>
<a href="https://tomiroba.github.io/Kubiko/"><img alt="Играть в браузере" height="56" src="docs/buttons/web.svg"></a>
<a href="https://github.com/TomiRoba/Kubiko/releases/latest/download/Kubiko.apk"><img alt="Скачать Kubiko для Android" height="56" src="docs/buttons/android.svg"></a>
<a href="https://github.com/TomiRoba/Kubiko/releases/latest/download/Kubiko.exe"><img alt="Скачать Kubiko для Windows" height="56" src="docs/buttons/windows.svg"></a>
<a href="https://github.com/TomiRoba/Kubiko/releases/download/v0.9.0/Kubiko-promo.mp4"><img alt="Смотреть ролик" height="56" src="docs/buttons/video.svg"></a>

[![версия](https://img.shields.io/github/v/release/TomiRoba/Kubiko?style=flat&labelColor=1c1c1f&color=ffcf5a&label=%D0%B2%D0%B5%D1%80%D1%81%D0%B8%D1%8F&logo=github&logoColor=ffcf5a)](https://github.com/TomiRoba/Kubiko/releases/latest)
[![загрузки](https://img.shields.io/github/downloads/TomiRoba/Kubiko/total?style=flat&labelColor=1c1c1f&color=ffcf5a&label=%D0%B7%D0%B0%D0%B3%D1%80%D1%83%D0%B7%D0%BA%D0%B8&logo=icloud&logoColor=ffcf5a)](https://github.com/TomiRoba/Kubiko/releases)
[![платформа](https://img.shields.io/badge/%D0%BF%D0%BB%D0%B0%D1%82%D1%84%D0%BE%D1%80%D0%BC%D0%B0-Android%20|%20Windows%20|%20Web-ffcf5a?style=flat&labelColor=1c1c1f)](https://github.com/TomiRoba/Kubiko/releases/latest)
[![Rust](https://img.shields.io/badge/%D1%8F%D0%B7%D1%8B%D0%BA-Rust-ffcf5a?style=flat&labelColor=1c1c1f&logo=rust&logoColor=ffcf5a)](https://github.com/TomiRoba/Kubiko)
[![лицензия](https://img.shields.io/github/license/TomiRoba/Kubiko?style=flat&labelColor=1c1c1f&color=ffcf5a&label=%D0%BB%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F)](LICENSE)

---

![Поле 8×8, поле 10×10 с бомбой, город на главном экране, настройки и светлая тема](docs/cards.webp)

</div>

## ✨ Что внутри

- 🧩 **Поле 8×8, где нельзя проиграть**: любая выданная фигура поместится, как бы вы ни ходили.
- 💣 **Поле 10×10** с обычными правилами: проиграть можно, зато бывают бомбы.
- 🎆 **Салют**: заряжается от линий и убирает самый полный ряд.
- 🏙️ **Городок** на главном экране растёт из очищенных рядов.
- ↩️ Ходы можно отменять сколько угодно.
- 🎨 **Шесть тем**; иконка и заставка меняются вместе с темой.
- 🎵 Пять спокойных мелодий.
- 💬 **В Telegram** игра продолжается на другом устройстве.
- 🌍 14 языков.
- ✋ Без рекламы и покупок.
- 📖 Бесплатно, с открытым кодом.

## 🎮 Как играть

Перетаскивайте фигуры на поле 8×8. Заполненный ряд или столбец исчезает.
Несколько очисток подряд дают комбо.

**Проиграть нельзя — и всё по-честному.** Фигуры никогда не меняются и не подсовываются:

- каждая тройка заранее проверяется: в каком бы порядке и куда бы вы ни ставили
  фигуры, остальные всё равно поместятся;
- тройки планируются целиком: крупные фигуры, которые вместе сжигают по 2–4 линии сразу;
- в тройке фигуры разные (повторы возможны только на очень тесном поле);
- партия начинается с пустого поля.

<details>
<summary><b>Два поля подробнее</b></summary>

- **8×8** — проиграть нельзя: любая выданная фигура поместится, как бы вы ни ходили.
- **10×10** — обычные правила, проиграть можно. Но нечестных фигур нет: каждая тройка при выдаче
  ставится целиком. Иногда в фигуре приходит бомба: очистите её ряд, и снесёт всё поле, а счёт останется.

На обоих полях очищенные ряды заряжают салют (он убирает самый полный ряд) и строят городок
на главном экране, а ходы можно отменять сколько угодно.

</details>

<details>
<summary><b>Все возможности</b></summary>

- 14 языков (по умолчанию язык системы, меняется в настройках): English, Русский, Українська, Қазақша, O‘zbekcha, Español, Português,
  Français, Deutsch, Italiano, Polski, Türkçe, Nederlands, Indonesia
- анимации, частицы, комбо
- 6 цветовых тем, включая светлую; иконка и заставка меняются вместе с темой
- обновляется сама: при запуске спрашивает у GitHub номер последней версии (о вас ничего не отправляется) и предлагает поставить её; проверку можно выключить в «Что нового»
- 5 спокойных мелодий: новая при каждом запуске, смена каждые 3 минуты или по кнопке
- короткая анимированная заставка
- громкость музыки и звуков, вибрация (вкл/выкл)
- партия и рекорд сохраняются
- все звуки и графика создаются кодом; без рекламы, покупок и доступа в интернет

</details>

## 📥 Скачать

**Играть сразу, без установки** (iPhone, Android, компьютер): в Telegram — [@PlayKubiko_bot](https://t.me/PlayKubiko_bot),
в браузере — [tomiroba.github.io/Kubiko](https://tomiroba.github.io/Kubiko/).

Готовые файлы — на странице [релизов](https://github.com/TomiRoba/Kubiko/releases/latest):

- **Windows:** `Kubiko.exe`
- **Android 8+:** `Kubiko.apk` (подписан отладочным ключом)

[Ролик со звуком](https://github.com/TomiRoba/Kubiko/releases/download/v0.9.0/Kubiko-promo.mp4) (20 секунд) снят на движке игры, исходники в [promo/source](promo/source).

## 🛠️ Для разработчиков

<details>
<summary><b>Запуск на компьютере и проверки</b></summary>

```
cargo run --release
```

Проверки:

```
cargo test --release
```

</details>

<details>
<summary><b>Версия для браузера</b></summary>

Вся игра в одном файле `dist/Kubiko.html`: открывается двойным щелчком, работает без интернета,
правила и раздача фигур те же, это тот же код на Rust, собранный в WebAssembly.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
python tools/make_web.py   # нужен Pillow
```

</details>

<details>
<summary><b>Telegram</b></summary>

Та же страница умеет работать мини-приложением Telegram: сохраняет игру в хранилище Telegram
(она продолжается на другом устройстве), вибрирует и на iPhone, берёт язык из Telegram.
Страницу нужно выложить по адресу с https, а потом подключить к боту:

```
KUBIKO_BOT_TOKEN=... python tools/telegram.py https://адрес/страницы/
```

Токен бота в репозиторий не попадает.
Выложенная страница — ветка `gh-pages`: это `dist/Kubiko.html` под именем `index.html`.

</details>

<details>
<summary><b>Сборка APK для Android</b></summary>

Нужны JDK, Android SDK и NDK. Команды выполняются в bash (в Windows — Git Bash):

```
rustup target add aarch64-linux-android armv7-linux-androideabi
ANDROID_HOME=/path/to/sdk bash android/build.sh
```

Готовый файл: `dist/kubiko.apk` (подписан отладочным ключом).

</details>

<details>
<summary><b>Добавить язык</b></summary>

Добавьте строку в `src/i18n.rs` и увеличьте размер массива `LANGS`.
Поддерживаются латиница и кириллица.

</details>

<details>
<summary><b>Иконка и релиз</b></summary>

Перед релизом: описать версию в `CHANGELOG.md`, собрать обе версии, запустить `python tools/release.py`
и приложить к релизу `update.txt` — по нему игра узнаёт об обновлении.

Все иконки создаются скриптом `python tools/make_icon.py` (нужен Pillow).

</details>

## 📜 Лицензии

Код — MIT. Шрифт Roboto (`assets/`) — Apache 2.0.
Файлы в `android/java` основаны на [miniquad](https://github.com/not-fl3/miniquad) (MIT / Apache 2.0).
