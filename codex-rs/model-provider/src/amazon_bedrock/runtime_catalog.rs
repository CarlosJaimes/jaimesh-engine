// JaiMesh modification: added Bedrock Runtime model profiles from OpenAI Codex 9abdaac471c7b6ffee86709c7b7a2aba2e576ca8 (Apache-2.0).
use codex_model_provider_info::AMAZON_BEDROCK_GPT_5_6_LUNA_MODEL_ID;
use codex_model_provider_info::AMAZON_BEDROCK_GPT_5_6_SOL_MODEL_ID;
use codex_model_provider_info::AMAZON_BEDROCK_GPT_5_6_TERRA_MODEL_ID;
use codex_model_provider_info::AMAZON_BEDROCK_GPT_6_ASTRA_MODEL_ID;
use codex_model_provider_info::AMAZON_BEDROCK_GPT_6_LUNA_MODEL_ID;
use codex_model_provider_info::AMAZON_BEDROCK_GPT_6_SOL_MODEL_ID;
use codex_protocol::openai_models::ModelsResponse;

use super::catalog::static_model_catalog;

const ROUTING_VARIANTS: [(&str, &str); 2] = [("global.", "Global"), ("us.", "US cross-region")];

pub(super) fn static_runtime_model_catalog() -> ModelsResponse {
    let base_models = static_model_catalog()
        .models
        .into_iter()
        .filter(|model| {
            matches!(
                model.slug.as_str(),
                AMAZON_BEDROCK_GPT_5_6_SOL_MODEL_ID
                    | AMAZON_BEDROCK_GPT_5_6_TERRA_MODEL_ID
                    | AMAZON_BEDROCK_GPT_5_6_LUNA_MODEL_ID
                    | AMAZON_BEDROCK_GPT_6_ASTRA_MODEL_ID
                    | AMAZON_BEDROCK_GPT_6_SOL_MODEL_ID
                    | AMAZON_BEDROCK_GPT_6_LUNA_MODEL_ID
            )
        })
        .collect::<Vec<_>>();
    // Keep established priorities and the default intact when adding the new profiles.
    let recent: ModelsResponse = serde_json::from_str(include_str!("../../runtime_models.json"))
        .expect("bundled Bedrock Runtime metadata must parse");
    let mut models =
        Vec::with_capacity(ROUTING_VARIANTS.len() * (base_models.len() + recent.models.len()));
    for group in [base_models, recent.models] {
        for (prefix, routing_label) in ROUTING_VARIANTS {
            for model in &group {
                let mut variant = model.clone();
                variant.slug = format!("{prefix}{}", model.slug);
                variant.display_name = format!("{} ({routing_label})", model.display_name);
                variant.priority = models.len() as i32;
                variant.supports_search_tool = false;
                models.push(variant);
            }
        }
    }
    ModelsResponse { models }
}

#[cfg(test)]
#[path = "runtime_catalog_tests.rs"]
mod tests;
