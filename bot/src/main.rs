use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

const API_TIMEOUT: Duration = Duration::from_secs(40);
const RETRY_DELAY: Duration = Duration::from_secs(3);

#[derive(Deserialize)]
struct ApiResponse<T> {
    ok: bool,
    result: Option<T>,
    description: Option<String>,
}

#[derive(Deserialize)]
struct Update {
    update_id: i64,
    inline_query: Option<InlineQuery>,
}

#[derive(Deserialize)]
struct InlineQuery {
    id: String,
}

fn read_config() -> Option<(String, String)> {
    let token = std::env::var("BOT_TOKEN").ok()?.trim().to_string();
    let url = std::env::var("MINI_APP_URL").ok()?.trim().to_string();
    if token.is_empty() || url.is_empty() {
        eprintln!("BOT_TOKEN и MINI_APP_URL должны быть заданы и непусты.");
        return None;
    }
    Some((token, url))
}

/// Thin wrapper: performs one bearer-free Bot API call and maps transport
/// failures, non-JSON bodies and `ok: false` answers into a single Result.
async fn call_api<T: for<'de> Deserialize<'de>>(
    client: &reqwest::Client,
    token: &str,
    method: &str,
    payload: &serde_json::Value,
) -> Result<T, String> {
    let url = format!("https://api.telegram.org/bot{token}/{method}");
    let response = client
        .post(url)
        .json(payload)
        .send()
        .await
        .map_err(|error| format!("{method}: transport error: {error}"))?;
    let body = response
        .text()
        .await
        .map_err(|error| format!("{method}: body read failed: {error}"))?;
    let parsed: ApiResponse<T> = serde_json::from_str(&body)
        .map_err(|error| format!("{method}: bad JSON ({error}): {body}"))?;
    if !parsed.ok {
        return Err(format!(
            "{method}: telegram error: {}",
            parsed.description.unwrap_or_else(|| "no description".to_string())
        ));
    }
    parsed.result.ok_or_else(|| format!("{method}: missing result"))
}

async fn answer_query(client: &reqwest::Client, token: &str, query_id: &str, app_url: &str) {
    let payload = json!({
        "inline_query_id": query_id,
        "cache_time": 1,
        "is_personal": true,
        "results": [{
            "type": "article",
            "id": "flower",
            "title": "Отправить цветок 🌸",
            "description": "Люблю тебя, Солнышко",
            "input_message_content": {
                "message_text": "для тебя, Солнышко 🌸"
            },
            "reply_markup": {
                "inline_keyboard": [[{
                    "text": "открыть",
                    "url": app_url
                }]]
            }
        }]
    });
    if let Err(error) = call_api::<bool>(client, token, "answerInlineQuery", &payload).await {
        eprintln!("{error}");
    }
}

#[tokio::main]
async fn main() {
    let Some((token, app_url)) = read_config() else {
        std::process::exit(1);
    };

    let client = match reqwest::Client::builder().timeout(API_TIMEOUT).build() {
        Ok(client) => client,
        Err(error) => {
            eprintln!("Не удалось создать HTTP-клиент: {error}");
            std::process::exit(1);
        }
    };

    let mut offset: Option<i64> = None;
    let mut backoff = RETRY_DELAY;
    eprintln!("Бот запущен, ожидание inline-запросов...");

    loop {
        let mut payload = json!({
            "timeout": 30,
            "allowed_updates": ["inline_query"]
        });
        if let Some(value) = offset {
            payload["offset"] = json!(value);
        }

        match call_api::<Vec<Update>>(&client, &token, "getUpdates", &payload).await {
            Ok(updates) => {
                backoff = RETRY_DELAY;
                for update in updates {
                    offset = Some(update.update_id + 1);
                    if let Some(query) = update.inline_query {
                        answer_query(&client, &token, &query.id, &app_url).await;
                    }
                }
            }
            Err(error) => {
                eprintln!("{error}");
                tokio::time::sleep(backoff).await;
                if backoff < Duration::from_secs(30) {
                    backoff += Duration::from_secs(2);
                }
            }
        }
    }
}
