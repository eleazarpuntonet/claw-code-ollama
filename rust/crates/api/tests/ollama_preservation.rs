//! Preservation Property Tests for Ollama Local Connection Fix
//!
//! This test suite verifies that the fix for Ollama model detection does NOT
//! break existing provider detection for non-Ollama models (Google, xAI, Claude)
//! and Ollama models that don't have the gemma prefix conflict.
//!
//! **IMPORTANT**: Follow observation-first methodology
//! - These tests capture the CURRENT behavior on UNFIXED code
//! - They verify that non-buggy inputs continue to work correctly after the fix
//!
//! **EXPECTED OUTCOME**: Tests PASS on both unfixed and fixed code
//! - Passing confirms no regressions in existing functionality
//!
//! **Validates: Requirements 3.1, 3.2, 3.3, 3.4**

use api::{detect_provider_kind, metadata_for_model, ProviderKind};
use proptest::prelude::*;

/// Proptest configuration for preservation tests
fn proptest_config() -> ProptestConfig {
    ProptestConfig {
        cases: 100,
        ..ProptestConfig::default()
    }
}

// ============================================================================
// Test Data Generators
// ============================================================================

/// Generator for Google model names (without colon)
fn arb_google_model() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("gemini-flash".to_string()),
        Just("gemini-pro".to_string()),
        Just("gemini-exp".to_string()),
        Just("gemini-1.5-flash".to_string()),
        Just("gemini-1.5-pro".to_string()),
        Just("gemini-2.0-flash".to_string()),
    ]
}

/// Generator for xAI model names
fn arb_xai_model() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("grok-3".to_string()),
        Just("grok-mini".to_string()),
        Just("grok-2".to_string()),
        Just("grok".to_string()),
    ]
}

/// Generator for Claude model names
fn arb_claude_model() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("claude-sonnet-4-6".to_string()),
        Just("claude-opus".to_string()),
        Just("claude-haiku".to_string()),
        Just("claude-3-opus".to_string()),
        Just("claude-3-sonnet".to_string()),
        Just("opus".to_string()),
    ]
}

/// Generator for Ollama models with common prefixes (non-conflicting)
fn arb_ollama_common_model() -> impl Strategy<Value = String> {
    (
        prop_oneof![
            Just("llama3.2".to_string()),
            Just("qwen2.5-coder".to_string()),
            Just("deepseek-r1".to_string()),
            Just("mistral".to_string()),
            Just("phi".to_string()),
            Just("codellama".to_string()),
        ],
        prop_oneof![
            Just("7b".to_string()),
            Just("13b".to_string()),
            Just("70b".to_string()),
            Just("latest".to_string()),
        ],
    )
        .prop_map(|(model, tag)| format!("{}:{}", model, tag))
}

// ============================================================================
// Preservation Property Tests
// ============================================================================

proptest! {
    #![proptest_config(proptest_config())]

    /// **Property 2: Preservation** - Google Model Detection
    ///
    /// **Validates: Requirements 3.1**
    ///
    /// This property verifies that Google models without the colon format
    /// continue to be detected as Google provider after the fix.
    ///
    /// **EXPECTED OUTCOME**: PASS on both unfixed and fixed code
    #[test]
    fn prop_google_models_preserved(model in arb_google_model()) {
        let provider = detect_provider_kind(&model);
        
        prop_assert_eq!(
            provider,
            ProviderKind::Google,
            "detect_provider_kind('{}') should return Google, not {:?}. \
             Google models without colon should continue to be detected as Google provider.",
            model,
            provider
        );

        // Also test metadata_for_model
        let metadata = metadata_for_model(&model);
        prop_assert!(
            metadata.is_some(),
            "metadata_for_model('{}') should return Some, not None",
            model
        );
        
        let metadata = metadata.unwrap();
        prop_assert_eq!(
            metadata.provider,
            ProviderKind::Google,
            "metadata_for_model('{}').provider should be Google, not {:?}",
            model,
            metadata.provider
        );
        prop_assert_eq!(
            metadata.auth_env,
            "GOOGLE_API_KEY",
            "metadata_for_model('{}').auth_env should be GOOGLE_API_KEY",
            model
        );
        prop_assert_eq!(
            metadata.base_url_env,
            "GOOGLE_BASE_URL",
            "metadata_for_model('{}').base_url_env should be GOOGLE_BASE_URL",
            model
        );
    }

    /// **Property 2: Preservation** - xAI Model Detection
    ///
    /// **Validates: Requirements 3.2**
    ///
    /// This property verifies that xAI models continue to be detected
    /// as xAI provider after the fix.
    ///
    /// **EXPECTED OUTCOME**: PASS on both unfixed and fixed code
    #[test]
    fn prop_xai_models_preserved(model in arb_xai_model()) {
        let provider = detect_provider_kind(&model);
        
        prop_assert_eq!(
            provider,
            ProviderKind::Xai,
            "detect_provider_kind('{}') should return Xai, not {:?}. \
             xAI models should continue to be detected as xAI provider.",
            model,
            provider
        );

        // Also test metadata_for_model
        let metadata = metadata_for_model(&model);
        prop_assert!(
            metadata.is_some(),
            "metadata_for_model('{}') should return Some, not None",
            model
        );
        
        let metadata = metadata.unwrap();
        prop_assert_eq!(
            metadata.provider,
            ProviderKind::Xai,
            "metadata_for_model('{}').provider should be Xai, not {:?}",
            model,
            metadata.provider
        );
        prop_assert_eq!(
            metadata.auth_env,
            "XAI_API_KEY",
            "metadata_for_model('{}').auth_env should be XAI_API_KEY",
            model
        );
        prop_assert_eq!(
            metadata.base_url_env,
            "XAI_BASE_URL",
            "metadata_for_model('{}').base_url_env should be XAI_BASE_URL",
            model
        );
    }

    /// **Property 2: Preservation** - Claude Model Detection
    ///
    /// **Validates: Requirements 3.2**
    ///
    /// This property verifies that Claude models continue to be detected
    /// as ClawApi provider after the fix.
    ///
    /// **EXPECTED OUTCOME**: PASS on both unfixed and fixed code
    #[test]
    fn prop_claude_models_preserved(model in arb_claude_model()) {
        let provider = detect_provider_kind(&model);
        
        prop_assert_eq!(
            provider,
            ProviderKind::ClawApi,
            "detect_provider_kind('{}') should return ClawApi, not {:?}. \
             Claude models should continue to be detected as ClawApi provider.",
            model,
            provider
        );

        // Also test metadata_for_model
        let metadata = metadata_for_model(&model);
        prop_assert!(
            metadata.is_some(),
            "metadata_for_model('{}') should return Some, not None",
            model
        );
        
        let metadata = metadata.unwrap();
        prop_assert_eq!(
            metadata.provider,
            ProviderKind::ClawApi,
            "metadata_for_model('{}').provider should be ClawApi, not {:?}",
            model,
            metadata.provider
        );
        prop_assert_eq!(
            metadata.auth_env,
            "ANTHROPIC_API_KEY",
            "metadata_for_model('{}').auth_env should be ANTHROPIC_API_KEY",
            model
        );
        prop_assert_eq!(
            metadata.base_url_env,
            "ANTHROPIC_BASE_URL",
            "metadata_for_model('{}').base_url_env should be ANTHROPIC_BASE_URL",
            model
        );
    }

    /// **Property 2: Preservation** - Ollama Non-Conflicting Models
    ///
    /// **Validates: Requirements 3.3**
    ///
    /// This property verifies that Ollama models with common prefixes
    /// (llama, qwen, deepseek, etc.) continue to be detected as Ollama
    /// provider after the fix.
    ///
    /// **EXPECTED OUTCOME**: PASS on both unfixed and fixed code
    #[test]
    fn prop_ollama_common_models_preserved(model in arb_ollama_common_model()) {
        let provider = detect_provider_kind(&model);
        
        prop_assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}. \
             Ollama models with common prefixes should continue to be detected as Ollama provider.",
            model,
            provider
        );

        // Also test metadata_for_model
        let metadata = metadata_for_model(&model);
        prop_assert!(
            metadata.is_some(),
            "metadata_for_model('{}') should return Some, not None",
            model
        );
        
        let metadata = metadata.unwrap();
        prop_assert_eq!(
            metadata.provider,
            ProviderKind::Ollama,
            "metadata_for_model('{}').provider should be Ollama, not {:?}",
            model,
            metadata.provider
        );
        prop_assert_eq!(
            metadata.auth_env,
            "OLLAMA_API_KEY",
            "metadata_for_model('{}').auth_env should be OLLAMA_API_KEY",
            model
        );
        prop_assert_eq!(
            metadata.base_url_env,
            "OLLAMA_BASE_URL",
            "metadata_for_model('{}').base_url_env should be OLLAMA_BASE_URL",
            model
        );
    }
}

// ============================================================================
// Unit Tests for Specific Preservation Cases
// ============================================================================

#[cfg(test)]
mod unit_tests {
    use super::*;

    /// Test specific case: gemini-flash should be detected as Google
    ///
    /// **Validates: Requirements 3.1**
    #[test]
    fn test_gemini_flash_is_google() {
        let model = "gemini-flash";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Google,
            "detect_provider_kind('{}') should return Google, not {:?}",
            model,
            provider
        );

        let metadata = metadata_for_model(model).expect("metadata should exist");
        assert_eq!(metadata.provider, ProviderKind::Google);
        assert_eq!(metadata.auth_env, "GOOGLE_API_KEY");
        assert_eq!(metadata.base_url_env, "GOOGLE_BASE_URL");
    }

    /// Test specific case: gemini-pro should be detected as Google
    ///
    /// **Validates: Requirements 3.1**
    #[test]
    fn test_gemini_pro_is_google() {
        let model = "gemini-pro";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Google,
            "detect_provider_kind('{}') should return Google, not {:?}",
            model,
            provider
        );

        let metadata = metadata_for_model(model).expect("metadata should exist");
        assert_eq!(metadata.provider, ProviderKind::Google);
        assert_eq!(metadata.auth_env, "GOOGLE_API_KEY");
        assert_eq!(metadata.base_url_env, "GOOGLE_BASE_URL");
    }

    /// Test specific case: grok-3 should be detected as xAI
    ///
    /// **Validates: Requirements 3.2**
    #[test]
    fn test_grok_3_is_xai() {
        let model = "grok-3";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Xai,
            "detect_provider_kind('{}') should return Xai, not {:?}",
            model,
            provider
        );

        let metadata = metadata_for_model(model).expect("metadata should exist");
        assert_eq!(metadata.provider, ProviderKind::Xai);
        assert_eq!(metadata.auth_env, "XAI_API_KEY");
        assert_eq!(metadata.base_url_env, "XAI_BASE_URL");
    }

    /// Test specific case: claude-sonnet-4-6 should be detected as ClawApi
    ///
    /// **Validates: Requirements 3.2**
    #[test]
    fn test_claude_sonnet_is_claw_api() {
        let model = "claude-sonnet-4-6";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::ClawApi,
            "detect_provider_kind('{}') should return ClawApi, not {:?}",
            model,
            provider
        );

        let metadata = metadata_for_model(model).expect("metadata should exist");
        assert_eq!(metadata.provider, ProviderKind::ClawApi);
        assert_eq!(metadata.auth_env, "ANTHROPIC_API_KEY");
        assert_eq!(metadata.base_url_env, "ANTHROPIC_BASE_URL");
    }

    /// Test specific case: llama3.2:7b should be detected as Ollama
    ///
    /// **Validates: Requirements 3.3**
    #[test]
    fn test_llama_7b_is_ollama() {
        let model = "llama3.2:7b";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}",
            model,
            provider
        );

        let metadata = metadata_for_model(model).expect("metadata should exist");
        assert_eq!(metadata.provider, ProviderKind::Ollama);
        assert_eq!(metadata.auth_env, "OLLAMA_API_KEY");
        assert_eq!(metadata.base_url_env, "OLLAMA_BASE_URL");
    }

    /// Test that models without colon and without known prefixes return None
    ///
    /// **Validates: Requirements 3.4**
    #[test]
    fn test_unknown_model_returns_none() {
        let model = "unknown-model-xyz";
        
        let metadata = metadata_for_model(model);
        assert!(
            metadata.is_none(),
            "metadata_for_model('{}') should return None for unknown models",
            model
        );
    }
}
