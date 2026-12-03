//! Les IA que Plume sait utiliser. Chaque utilisateur choisit la sienne et apporte sa propre clé API.
//! Ajouter une IA = ajouter une entrée dans `PROVIDERS`. Plume ne se connecte qu'aux adresses de cette liste.
//!
//! Identifiants des modèles vérifiés dans la doc de chaque fournisseur le 2 décembre 2026.
//! Ils changent souvent : ils restent modifiables dans les réglages avancés.

use serde::Serialize;

use crate::settings::Models;

/// Façon de parler à l'API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    /// API d'Anthropic (`/v1/messages`, en-tête `x-api-key`).
    Anthropic,
    /// Format d'OpenAI (`/chat/completions`, en-tête `Authorization: Bearer`), repris par les autres fournisseurs.
    OpenAi,
}

#[derive(Debug)]
pub struct Provider {
    /// Identifiant stable, enregistré dans les réglages.
    pub id: &'static str,
    /// Nom de l'IA, celui que tout le monde connaît.
    pub label: &'static str,
    /// Entreprise chez qui on crée la clé et on paie.
    pub vendor: &'static str,
    pub api: Api,
    /// Adresse de base de l'API, sans barre finale.
    pub base_url: &'static str,
    /// Page où l'on crée une clé API.
    pub key_url: &'static str,
    /// Début typique d'une clé, affiché en exemple dans le champ.
    pub key_placeholder: &'static str,
    /// Modèles par défaut : Rapide, Équilibré, Max.
    pub models: [&'static str; 3],
}

impl Provider {
    pub fn default_models(&self) -> Models {
        Models {
            fast: self.models[0].to_string(),
            balanced: self.models[1].to_string(),
            max: self.models[2].to_string(),
        }
    }
}

/// IA proposée par défaut au premier lancement.
pub const DEFAULT: &str = "anthropic";

pub static PROVIDERS: &[Provider] = &[
    Provider {
        id: "anthropic",
        label: "Claude",
        vendor: "Anthropic",
        api: Api::Anthropic,
        base_url: "https://api.anthropic.com",
        key_url: "https://platform.claude.com/settings/keys",
        key_placeholder: "sk-ant-…",
        models: ["claude-haiku-5-5", "claude-sonnet-5-5", "claude-opus-5-5"],
    },
    Provider {
        id: "openai",
        label: "ChatGPT",
        vendor: "OpenAI",
        api: Api::OpenAi,
        base_url: "https://api.openai.com/v1",
        key_url: "https://platform.openai.com/settings/organization/api-keys",
        key_placeholder: "sk-…",
        models: ["gpt-6-luna", "gpt-6.2-sol", "gpt-6.2-astra"],
    },
    Provider {
        id: "gemini",
        label: "Gemini",
        vendor: "Google",
        api: Api::OpenAi,
        base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
        key_url: "https://aistudio.google.com/apikey",
        key_placeholder: "AIza…",
        models: ["gemini-3.5-flash-lite", "gemini-3.6-flash", "gemini-4-carbon"],
    },
    Provider {
        id: "mistral",
        label: "Mistral",
        vendor: "Mistral AI",
        api: Api::OpenAi,
        base_url: "https://api.mistral.ai/v1",
        key_url: "https://console.mistral.ai/api-keys",
        key_placeholder: "",
        models: ["mistral-small-latest", "mistral-medium-latest", "mistral-large-latest"],
    },
    Provider {
        id: "xai",
        label: "Grok",
        vendor: "xAI",
        api: Api::OpenAi,
        base_url: "https://api.x.ai/v1",
        key_url: "https://console.x.ai",
        key_placeholder: "xai-…",
        models: ["grok-4.20-0309-non-reasoning", "grok-4.3", "grok-4.7"],
    },
    Provider {
        id: "deepseek",
        label: "DeepSeek",
        vendor: "DeepSeek",
        api: Api::OpenAi,
        base_url: "https://api.deepseek.com",
        key_url: "https://platform.deepseek.com/api_keys",
        key_placeholder: "sk-…",
        models: ["deepseek-flash", "deepseek-flash", "deepseek-v4-pro"],
    },
];

pub fn get(id: &str) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|p| p.id == id)
}

pub fn is_supported(id: &str) -> bool {
    get(id).is_some()
}

/// Ce que l'interface sait d'une IA (pas d'adresse : c'est le Rust qui ouvre les liens et appelle les API).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub vendor: &'static str,
    pub key_placeholder: &'static str,
    pub default_models: Models,
}

pub fn infos() -> Vec<ProviderInfo> {
    PROVIDERS
        .iter()
        .map(|p| ProviderInfo {
            id: p.id,
            label: p.label,
            vendor: p.vendor,
            key_placeholder: p.key_placeholder,
            default_models: p.default_models(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_liste_est_coherente() {
        assert!(is_supported(DEFAULT));
        for p in PROVIDERS {
            assert!(p.base_url.starts_with("https://"), "{} : API pas en HTTPS", p.id);
            assert!(p.key_url.starts_with("https://"), "{} : lien de clé pas en HTTPS", p.id);
            assert!(!p.base_url.ends_with('/'), "{} : barre finale dans l'adresse", p.id);
            assert!(p.models.iter().all(|m| !m.trim().is_empty()), "{} : modèle vide", p.id);
            assert_eq!(PROVIDERS.iter().filter(|q| q.id == p.id).count(), 1, "{} en double", p.id);
        }
    }

    #[test]
    fn au_moins_six_ia() {
        for id in ["anthropic", "openai", "gemini", "mistral", "xai", "deepseek"] {
            assert!(is_supported(id), "{id} manquant");
        }
    }
}
