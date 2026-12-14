// JaiMesh modification: added Bedrock Runtime model profiles from OpenAI Codex 9abdaac471c7b6ffee86709c7b7a2aba2e576ca8 (Apache-2.0).
use codex_protocol::protocol::MultiAgentVersion;
use pretty_assertions::assert_eq;

use super::static_runtime_model_catalog;

#[test]
fn runtime_catalog_includes_supported_cross_region_models_in_priority_order() {
    let catalog = static_runtime_model_catalog();

    assert_eq!(
        catalog
            .models
            .iter()
            .map(|model| (
                model.slug.as_str(),
                model.display_name.as_str(),
                model.priority,
            ))
            .collect::<Vec<_>>(),
        vec![
            ("global.openai.gpt-6-sol", "GPT-6 Sol (Global)", 0),
            ("global.openai.gpt-6-astra", "GPT-6-Astra (Global)", 1),
            ("global.openai.gpt-6-luna", "GPT-6 Luna (Global)", 2),
            ("global.openai.gpt-5.6-sol", "GPT-5.6 Sol (Global)", 3),
            ("global.openai.gpt-5.6-terra", "GPT-5.6 Terra (Global)", 4),
            ("global.openai.gpt-5.6-luna", "GPT-5.6 Luna (Global)", 5),
            ("us.openai.gpt-6-sol", "GPT-6 Sol (US cross-region)", 6),
            ("us.openai.gpt-6-astra", "GPT-6-Astra (US cross-region)", 7),
            ("us.openai.gpt-6-luna", "GPT-6 Luna (US cross-region)", 8),
            ("us.openai.gpt-5.6-sol", "GPT-5.6 Sol (US cross-region)", 9),
            (
                "us.openai.gpt-5.6-terra",
                "GPT-5.6 Terra (US cross-region)",
                10
            ),
            (
                "us.openai.gpt-5.6-luna",
                "GPT-5.6 Luna (US cross-region)",
                11
            ),
            ("global.openai.gpt-6.3-astra", "GPT-6.3 Astra (Global)", 12),
            ("global.openai.gpt-6.2-sol", "GPT-6.2 Sol (Global)", 13),
            ("global.openai.gpt-6.2-astra", "GPT-6.2 Astra (Global)", 14),
            ("global.openai.gpt-6.1-sol", "GPT-6.1 Sol (Global)", 15),
            ("global.openai.gpt-6.1-terra", "GPT-6.1 Terra (Global)", 16),
            (
                "us.openai.gpt-6.3-astra",
                "GPT-6.3 Astra (US cross-region)",
                17
            ),
            ("us.openai.gpt-6.2-sol", "GPT-6.2 Sol (US cross-region)", 18),
            (
                "us.openai.gpt-6.2-astra",
                "GPT-6.2 Astra (US cross-region)",
                19
            ),
            ("us.openai.gpt-6.1-sol", "GPT-6.1 Sol (US cross-region)", 20),
            (
                "us.openai.gpt-6.1-terra",
                "GPT-6.1 Terra (US cross-region)",
                21
            ),
        ]
    );
}

#[test]
fn runtime_catalog_disables_web_search_without_overriding_review_models() {
    for model in static_runtime_model_catalog().models {
        assert_eq!(model.auto_review_model_override, None);
        assert!(!model.supports_search_tool);
        assert_eq!(model.multi_agent_version, Some(MultiAgentVersion::V1));
        assert!(
            !model
                .input_modalities
                .contains(&codex_protocol::openai_models::InputModality::Audio)
        );
        assert!(model.service_tiers.is_empty());
        assert!(!model.use_responses_lite);
    }
}
