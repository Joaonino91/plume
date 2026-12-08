//! Appels aux API des IA. Tous partent d'ici, jamais de l'interface web.
//!
//! Deux formats seulement (voir providers.rs) :
//! - Anthropic : `POST /v1/messages`, en-tête `x-api-key`, flux SSE (`content_block_delta` / `text_delta`) ;
//! - OpenAI, repris par Gemini, Mistral, xAI et DeepSeek : `POST /chat/completions`,
//!   en-tête `Authorization: Bearer`, flux SSE (`choices[0].delta.content`, puis `[DONE]`).
//!
//! Formats vérifiés dans la doc le 3 décembre 2026. Les réglages qui varient d'un modèle à l'autre
//! (effort de réflexion, modèle de secours) sont optionnels : si l'IA les refuse, on réessaie sans.

use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde_json::{json, Value};

use crate::{
    error::ErrorCode,
    providers::{Api, Provider},
    sse::{SseEvent, SseParser},
};

/// Version de l'API d'Anthropic. `2026-10-21` retire seulement des réglages que Plume n'envoie pas.
const ANTHROPIC_VERSION: &str = "2026-10-21";
/// Modèle de secours d'Anthropic : si Opus ou Sonnet refuse un texte, un autre modèle prend le relais.
const ANTHROPIC_FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
/// Si l'IA ne dit plus rien pendant ce temps, on considère la connexion perdue.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// Au-delà, on n'envoie rien : ce n'est plus « un texte », et ça coûterait cher.
pub const MAX_TEXT_CHARS: usize = 100_000;

/// Client HTTP partagé, pour les IA et la recherche de mises à jour.
pub fn http_client() -> Client {
    secure_builder()
        .user_agent(concat!("Plume/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .build()
        // Le repli garde les mêmes protections. S'il échoue aussi (TLS du système inutilisable),
        // `Client::new()` aurait échoué de la même façon : il s'arrête lui aussi sur cette erreur.
        .unwrap_or_else(|_| secure_builder().build().expect("client HTTP"))
}

/// HTTPS seulement, et aucune redirection suivie : une redirection vers un autre serveur garderait
/// l'en-tête `x-api-key` (reqwest ne retire que les en-têtes standard, comme `Authorization`).
/// Les API des IA et de GitHub répondent directement : une redirection est une erreur.
fn secure_builder() -> reqwest::ClientBuilder {
    Client::builder().https_only(true).redirect(reqwest::redirect::Policy::none())
}

/// Vérifie une clé avec un appel gratuit (la liste des modèles), sans rien envoyer d'autre.
pub async fn check_key(http: &Client, provider: &Provider, key: &str) -> Result<(), ErrorCode> {
    let request = match provider.api {
        Api::Anthropic => http
            .get(format!("{}/v1/models", provider.base_url))
            .query(&[("limit", "1")])
            .header("x-api-key", key)
            .header("anthropic-version", ANTHROPIC_VERSION),
        Api::OpenAi => http.get(format!("{}/models", provider.base_url)).bearer_auth(key),
    };
    let response = request
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|err| transport_error(&err))?;

    let status = response.status();
    if status.is_success() {
        return Ok(());
    }
    let body = response.text().await.unwrap_or_default();
    Err(classify(status, &body))
}

/// Une demande prête à partir.
#[derive(Debug, Clone)]
pub struct Request {
    pub system: String,
    pub user: String,
    pub model: String,
    pub max_tokens: u32,
    /// Profondeur de réflexion : « low » pour Rapide et Équilibré, « medium » pour Max.
    pub effort: &'static str,
}

/// `max_tokens` proportionnel au texte : 2 × sa longueur estimée en tokens, plus une marge
/// pour la réponse et pour la réflexion du modèle, avec un plafond.
pub fn max_tokens_for(text: &str) -> u32 {
    let estimated = u32::try_from(text.chars().count() / 3).unwrap_or(u32::MAX / 4);
    estimated.saturating_mul(2).saturating_add(512 + 2048).min(32_000)
}

/// Réglages optionnels, retirés si l'IA les refuse (erreur 400 ou 422 qui les nomme).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Optional {
    /// Anthropic : `output_config.effort`.
    Effort,
    /// Anthropic : modèle de secours.
    Fallbacks,
    /// Format OpenAI : `reasoning_effort`.
    ReasoningEffort,
    /// Format OpenAI : `max_completion_tokens` (sinon `max_tokens`).
    MaxCompletionTokens,
}

impl Optional {
    fn mentioned_in(self, body: &str) -> bool {
        let words: &[&str] = match self {
            Optional::Effort => &["effort", "output_config"],
            Optional::Fallbacks => &["fallback"],
            Optional::ReasoningEffort => &["reasoning_effort", "reasoning effort"],
            Optional::MaxCompletionTokens => &["max_completion_tokens"],
        };
        let lower = body.to_lowercase();
        words.iter().any(|w| lower.contains(w))
    }
}

/// Le modèle de secours n'existe que pour certains modèles de Claude (pas Haiku).
fn supports_fallbacks(model: &str) -> bool {
    ["claude-opus-5", "claude-sonnet-5-5", "claude-fable-5"]
        .iter()
        .any(|prefix| model.starts_with(prefix))
}

/// Construit la requête HTTP et la liste des réglages optionnels qu'elle contient.
fn build_request(
    http: &Client,
    provider: &Provider,
    key: &str,
    req: &Request,
    dropped: &[Optional],
) -> (reqwest::RequestBuilder, Vec<Optional>) {
    let mut sent = Vec::new();
    match provider.api {
        Api::Anthropic => {
            let mut body = json!({
                "model": req.model,
                "max_tokens": req.max_tokens,
                "stream": true,
                "system": req.system,
                "messages": [{ "role": "user", "content": req.user }],
            });
            if !dropped.contains(&Optional::Effort) {
                body["output_config"] = json!({ "effort": req.effort });
                sent.push(Optional::Effort);
            }
            let mut builder = http
                .post(format!("{}/v1/messages", provider.base_url))
                .header("x-api-key", key)
                .header("anthropic-version", ANTHROPIC_VERSION);
            if supports_fallbacks(&req.model) && !dropped.contains(&Optional::Fallbacks) {
                body["fallbacks"] = json!("default");
                builder = builder.header("anthropic-beta", ANTHROPIC_FALLBACK_BETA);
                sent.push(Optional::Fallbacks);
            }
            (builder.json(&body), sent)
        }
        Api::OpenAi => {
            let mut body = json!({
                "model": req.model,
                "stream": true,
                "messages": [
                    { "role": "system", "content": req.system },
                    { "role": "user", "content": req.user },
                ],
            });
            // OpenAI attend `max_completion_tokens` ; les autres, `max_tokens`.
            if provider.id == "openai" && !dropped.contains(&Optional::MaxCompletionTokens) {
                body["max_completion_tokens"] = json!(req.max_tokens);
                sent.push(Optional::MaxCompletionTokens);
            } else {
                body["max_tokens"] = json!(req.max_tokens);
            }
            // Effort de réflexion : compris par OpenAI et par Gemini (passerelle compatible).
            if matches!(provider.id, "openai" | "gemini") && !dropped.contains(&Optional::ReasoningEffort) {
                body["reasoning_effort"] = json!(req.effort);
                sent.push(Optional::ReasoningEffort);
            }
            let builder = http
                .post(format!("{}/chat/completions", provider.base_url))
                .bearer_auth(key)
                .json(&body);
            (builder, sent)
        }
    }
}

/// Ce qu'apporte un événement du flux.
#[derive(Debug, PartialEq, Eq)]
enum Item {
    Text(String),
    Done,
    Error(ErrorCode),
    Nothing,
}

fn anthropic_item(event: &SseEvent) -> Item {
    let Ok(json) = serde_json::from_str::<Value>(&event.data) else {
        return Item::Nothing;
    };
    match json["type"].as_str() {
        // Seul le texte compte : les blocs de réflexion (vides par défaut) sont ignorés.
        Some("content_block_delta") if json["delta"]["type"] == "text_delta" => {
            Item::Text(json["delta"]["text"].as_str().unwrap_or_default().to_string())
        }
        Some("message_delta") if json["delta"]["stop_reason"] == "refusal" => Item::Error(ErrorCode::Refused),
        Some("message_stop") => Item::Done,
        Some("error") => Item::Error(classify_error_type(&json["error"])),
        _ => Item::Nothing,
    }
}

fn openai_item(event: &SseEvent) -> Item {
    let data = event.data.trim();
    if data == "[DONE]" {
        return Item::Done;
    }
    let Ok(json) = serde_json::from_str::<Value>(data) else {
        return Item::Nothing;
    };
    if let Some(error) = json.get("error") {
        return Item::Error(classify_error_type(error));
    }
    let choice = &json["choices"][0];
    if choice["finish_reason"] == "content_filter" {
        return Item::Error(ErrorCode::Refused);
    }
    match &choice["delta"]["content"] {
        Value::String(text) => Item::Text(text.clone()),
        // Certains modèles envoient le contenu en morceaux typés.
        Value::Array(parts) => Item::Text(parts.iter().filter_map(|p| p["text"].as_str()).collect()),
        _ => Item::Nothing,
    }
}

/// Envoie la demande et appelle `on_text` à chaque morceau de texte reçu.
/// Une tâche annulée (relance, changement de mode, popup masquée) s'arrête net, sans erreur.
pub async fn stream(
    http: &Client,
    provider: &Provider,
    key: &str,
    req: &Request,
    mut on_text: impl FnMut(&str),
) -> Result<(), ErrorCode> {
    let mut dropped: Vec<Optional> = Vec::new();
    for _ in 0..4 {
        let (builder, sent) = build_request(http, provider, key, req, &dropped);
        let mut response = builder.send().await.map_err(|err| transport_error(&err))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            if matches!(status.as_u16(), 400 | 422) {
                if let Some(option) = sent.iter().copied().find(|o| o.mentioned_in(&body)) {
                    dropped.push(option);
                    continue;
                }
            }
            return Err(classify(status, &body));
        }

        let mut parser = SseParser::default();
        loop {
            let chunk = match tokio::time::timeout(IDLE_TIMEOUT, response.chunk()).await {
                Err(_) => return Err(ErrorCode::Offline),
                Ok(Err(err)) => return Err(transport_error(&err)),
                Ok(Ok(None)) => return Ok(()),
                Ok(Ok(Some(chunk))) => chunk,
            };
            for event in parser.push(&chunk) {
                let item = match provider.api {
                    Api::Anthropic => anthropic_item(&event),
                    Api::OpenAi => openai_item(&event),
                };
                match item {
                    Item::Text(text) => on_text(&text),
                    Item::Done => return Ok(()),
                    Item::Error(code) => return Err(code),
                    Item::Nothing => {}
                }
            }
        }
    }
    Err(ErrorCode::Unknown)
}

/// Erreur dans le corps d'une réponse (`{"type": "overloaded_error", "message": …}`), en plein flux ou non.
fn classify_error_type(error: &Value) -> ErrorCode {
    let kind = error["type"].as_str().or_else(|| error["code"].as_str()).unwrap_or_default();
    let status = match kind {
        "authentication_error" | "invalid_api_key" => 401,
        "billing_error" | "insufficient_quota" => 402,
        "permission_error" => 403,
        "not_found_error" | "model_not_found" => 404,
        "request_too_large" => 413,
        "rate_limit_error" | "rate_limit_exceeded" => 429,
        "overloaded_error" => 529,
        "api_error" | "server_error" => 500,
        _ => 400,
    };
    classify(StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST), &error.to_string())
}

/// Traduit une réponse d'erreur en code compris par l'interface, qui affiche le message traduit.
/// Chaque fournisseur le dit à sa façon : on regarde le code HTTP et quelques mots du message.
pub fn classify(status: StatusCode, body: &str) -> ErrorCode {
    let code = status.as_u16();
    let lower = body.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));

    if code == 402 || (code != 401 && has(&["credit", "insufficient_quota", "insufficient balance", "billing_error", "spend limit", "spend cap"])) {
        return ErrorCode::NoCredits;
    }
    if code == 401
        || code == 403
        || has(&["api key not valid", "api_key_invalid", "invalid api key", "incorrect api key", "invalid x-api-key", "authentication fails"])
    {
        return ErrorCode::InvalidKey;
    }
    if code == 404 || (lower.contains("model") && has(&["not found", "does not exist", "invalid model", "unknown model", "not_found"])) {
        return ErrorCode::ModelNotFound;
    }
    if code == 413 || has(&["too long", "context length", "context window", "maximum context", "too many tokens", "request_too_large"]) {
        return ErrorCode::TooLong;
    }
    match code {
        429 => ErrorCode::RateLimited,
        500..=599 => ErrorCode::Overloaded,
        _ => ErrorCode::Unknown,
    }
}

fn transport_error(err: &reqwest::Error) -> ErrorCode {
    if err.is_builder() {
        // Un en-tête impossible à construire : la clé contient des caractères interdits.
        ErrorCode::InvalidKey
    } else if err.is_connect() || err.is_timeout() || err.is_request() {
        ErrorCode::Offline
    } else {
        ErrorCode::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(status: u16, body: &str) -> ErrorCode {
        classify(StatusCode::from_u16(status).unwrap(), body)
    }

    fn event(data: &str) -> SseEvent {
        SseEvent { event: None, data: data.into() }
    }

    #[test]
    fn cle_refusee_chez_chaque_fournisseur() {
        assert_eq!(code(401, r#"{"error":{"type":"authentication_error","message":"invalid x-api-key"}}"#), ErrorCode::InvalidKey);
        assert_eq!(code(401, r#"{"error":{"message":"Incorrect API key provided: sk-abc."}}"#), ErrorCode::InvalidKey);
        assert_eq!(code(400, r#"[{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT"}}]"#), ErrorCode::InvalidKey);
        assert_eq!(code(401, r#"{"detail":"Invalid API Key"}"#), ErrorCode::InvalidKey);
        assert_eq!(code(401, r#"{"error":{"message":"Authentication Fails, Your api key is invalid"}}"#), ErrorCode::InvalidKey);
        assert_eq!(code(403, "{}"), ErrorCode::InvalidKey);
    }

    #[test]
    fn plus_de_credits() {
        assert_eq!(code(400, r#"{"error":{"message":"Your credit balance is too low to access the Anthropic API."}}"#), ErrorCode::NoCredits);
        assert_eq!(code(402, r#"{"error":{"type":"billing_error"}}"#), ErrorCode::NoCredits);
        assert_eq!(code(429, r#"{"error":{"type":"insufficient_quota","code":"credit_balance_exhausted"}}"#), ErrorCode::NoCredits);
        assert_eq!(code(402, r#"{"error":{"message":"Insufficient Balance"}}"#), ErrorCode::NoCredits);
        assert_eq!(code(403, r#"{"error":"Your team does not have any credits yet."}"#), ErrorCode::NoCredits);
    }

    #[test]
    fn modele_inconnu() {
        assert_eq!(code(404, r#"{"error":{"type":"not_found_error","message":"model: claude-x"}}"#), ErrorCode::ModelNotFound);
        assert_eq!(code(400, r#"{"message":"Invalid model: mistral-giant"}"#), ErrorCode::ModelNotFound);
    }

    #[test]
    fn texte_trop_long() {
        assert_eq!(code(413, "{}"), ErrorCode::TooLong);
        assert_eq!(code(400, r#"{"error":{"message":"This model's maximum context length is 128000 tokens."}}"#), ErrorCode::TooLong);
    }

    #[test]
    fn trop_de_requetes_et_surcharge() {
        assert_eq!(code(429, r#"{"error":{"type":"rate_limit_error"}}"#), ErrorCode::RateLimited);
        assert_eq!(code(529, r#"{"error":{"type":"overloaded_error"}}"#), ErrorCode::Overloaded);
        assert_eq!(code(503, ""), ErrorCode::Overloaded);
        assert_eq!(code(400, "{}"), ErrorCode::Unknown);
    }

    #[test]
    fn flux_anthropic() {
        assert_eq!(
            anthropic_item(&event(r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Bon"}}"#)),
            Item::Text("Bon".into())
        );
        assert_eq!(anthropic_item(&event(r#"{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":""}}"#)), Item::Nothing);
        assert_eq!(anthropic_item(&event(r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#)), Item::Nothing);
        assert_eq!(anthropic_item(&event(r#"{"type":"message_delta","delta":{"stop_reason":"refusal"}}"#)), Item::Error(ErrorCode::Refused));
        assert_eq!(anthropic_item(&event(r#"{"type":"message_stop"}"#)), Item::Done);
        assert_eq!(
            anthropic_item(&event(r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#)),
            Item::Error(ErrorCode::Overloaded)
        );
    }

    #[test]
    fn flux_format_openai() {
        assert_eq!(openai_item(&event(r#"{"choices":[{"delta":{"content":"Hola"}}]}"#)), Item::Text("Hola".into()));
        assert_eq!(openai_item(&event(r#"{"choices":[{"delta":{"role":"assistant"}}]}"#)), Item::Nothing);
        assert_eq!(openai_item(&event(r#"{"choices":[{"delta":{"content":[{"type":"text","text":"Ciao"}]}}]}"#)), Item::Text("Ciao".into()));
        assert_eq!(openai_item(&event(r#"{"choices":[{"delta":{},"finish_reason":"content_filter"}]}"#)), Item::Error(ErrorCode::Refused));
        assert_eq!(openai_item(&event(" [DONE]")), Item::Done);
        assert_eq!(openai_item(&event(r#"{"error":{"type":"rate_limit_exceeded","message":"slow down"}}"#)), Item::Error(ErrorCode::RateLimited));
    }

    #[test]
    fn reglages_optionnels_reconnus_dans_les_erreurs() {
        assert!(Optional::Effort.mentioned_in(r#"{"error":{"message":"output_config.effort: not supported"}}"#));
        assert!(Optional::ReasoningEffort.mentioned_in("Unrecognized request argument supplied: reasoning_effort"));
        assert!(Optional::MaxCompletionTokens.mentioned_in("Unsupported parameter: 'max_completion_tokens'"));
        assert!(!Optional::Fallbacks.mentioned_in("invalid model"));
    }

    #[test]
    fn modele_de_secours_seulement_pour_opus_et_sonnet() {
        assert!(supports_fallbacks("claude-opus-5-5"));
        assert!(supports_fallbacks("claude-sonnet-5-5"));
        assert!(!supports_fallbacks("claude-haiku-5-5"));
    }

    #[test]
    fn max_tokens_proportionnel_avec_plafond() {
        assert_eq!(max_tokens_for(""), 2_560);
        assert_eq!(max_tokens_for(&"a".repeat(3_000)), 2_000 + 2_560);
        assert_eq!(max_tokens_for(&"a".repeat(1_000_000)), 32_000);
    }
}
