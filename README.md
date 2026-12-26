# flower-app

Telegram Mini App: распускающийся цветок, собранный из символов фразы
«Люблю тебя, Солнышко », на чёрном фоне. Чистый HTML5 Canvas 2D, без библиотек.

## Что внутри

| Путь | Назначение |
| --- | --- |
| `index.html` | Мини-приложение целиком (CSS + JS внутри). Разворачивается на GitHub Pages. |
| `bot/` | Inline-бот на Rust (`tokio` + `reqwest`), long polling. Отдаёт `InlineQueryResultArticle` с url-кнопкой на Mini App. |

## Мини-приложение

- 3D-роза из трёх слоёв лепестков, каждая точка поверхности — символ фразы.
- Перспективная проекция, вращение по Y, наклон по X, сортировка по глубине.
- Цикл 15 секунд: раскрытие → вращение и «дыхание» → разлёт и затухание → чёрный кадр.
- Фразу можно переопределить: `index.html?text=...`.

## Бот

```powershell
cd bot
$env:BOT_TOKEN = "123456:AA..."
$env:MINI_APP_URL = "https://t.me/your_bot/sun"
cargo build --release
.\target\release\flower-bot.exe
```

Переменные окружения:

- `BOT_TOKEN` — токен от `@BotFather`.
- `MINI_APP_URL` — прямая ссылка на Mini App вида `https://t.me/<bot>/<app>`.

## Настройка Telegram

1. `@BotFather` → `/newbot`, затем `/setinline` (placeholder любой).
2. `Settings → Pages → Deploy from a branch: main / root` → HTTPS-адрес `https://<ник>.github.io/flower-app/`.
3. `@BotFather` → `/newapp`: выбрать бота, указать URL с GitHub Pages и короткое имя → получить `https://t.me/<bot>/<app>`.
