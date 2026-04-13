//! Bug Condition Exploration Test for Ollama Local Connection Fix
//!
//! This test suite explores the bug condition where models with Ollama format
//! (model:tag) but with "gemma" prefix are incorrectly detected as Google models
//! instead of Ollama models.
//!
//! **CRITICAL**: This test MUST FAIL on unfixed code - failure confirms the bug exists
//! **DO NOT attempt to fix the test or the code when it fails**
//! **NOTE**: This test encodes the expected behavior - it will validate the fix when it passes
//!
//! **Validates: Requirements 1.1, 1.2, 1.3, 2.1, 2.2, 2.3**

use api::{detect_provider_kind, ProviderKind};
use proptest::prelude::*;

/// Proptest configuration for bug exploration tests
fn proptest_config() -> ProptestConfig {
    ProptestConfig {
        cases: 100,
        ..ProptestConfig::default()
    }
}

// ============================================================================
// Test Data Generators
// ============================================================================

/// Generator for Ollama model tags (the part after the colon)
fn arb_ollama_tag() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("7b".to_string()),
        Just("13b".to_string()),
        Just("26b".to_string()),
        Just("70b".to_string()),
        Just("latest".to_string()),
        Just("instruct".to_string()),
        prop::string::string_regex("[0-9]{1,3}b").unwrap(),
        prop::string::string_regex("[a-z0-9.-]{1,10}").unwrap(),
    ]
}

/// Generator for Ollama model names with "gemma" prefix and colon format
/// These are the models that trigger the bug condition
fn arb_gemma_ollama_model() -> impl Strategy<Value = String> {
    (
        prop_oneof![
            Just("gemma".to_string()),
            Just("gemma2".to_string()),
            Just("gemma4".to_string()),
        ],
        arb_ollama_tag(),
    )
        .prop_map(|(prefix, tag)| format!("{}:{}", prefix, tag))
}

/// Generator for any Ollama format model (with colon)
fn arb_ollama_format_model() -> impl Strategy<Value = String> {
    (
        prop_oneof![
            Just("llama3.2".to_string()),
            Just("qwen2.5-coder".to_string()),
            Just("deepseek-r1".to_string()),
            Just("mistral".to_string()),
            Just("phi".to_string()),
            Just("codellama".to_string()),
            Just("gemma".to_string()),
            Just("gemma2".to_string()),
            Just("gemma4".to_string()),
        ],
        arb_ollama_tag(),
    )
        .prop_map(|(model, tag)| format!("{}:{}", model, tag))
}

// ============================================================================
// Bug Condition Exploration Tests
// ============================================================================

proptest! {
    #![proptest_config(proptest_config())]

    /// **Property 1: Bug Condition** - Ollama Format Detection with Gemma Prefix
    ///
    /// **Validates: Requirements 1.1, 1.2, 1.3, 2.1, 2.2, 2.3**
    ///
    /// This property tests that models with Ollama format (model:tag) are correctly
    /// detected as Ollama provider, even when they have a "gemma" prefix that might
    /// conflict with Google's Gemma models.
    ///
    /// **EXPECTED OUTCOME ON UNFIXED CODE**: This test WILL FAIL
    /// - The test failure confirms the bug exists
    /// - Counterexamples will show models incorrectly detected as Google
    ///
    /// **EXPECTED OUTCOME ON FIXED CODE**: This test WILL PASS
    /// - The test passing confirms the bug is fixed
    /// - All Ollama format models are correctly detected as Ollama provider
    #[test]
    fn prop_ollama_format_detection_with_gemma_prefix(model in arb_gemma_ollama_model()) {
        // Test detect_provider_kind returns Ollama
        let provider = detect_provider_kind(&model);
        
        prop_assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}. \
             Models with format 'model:tag' should be detected as Ollama provider, \
             even when they have a 'gemma' prefix.",
            model,
            provider
        );
    }

    /// **Property 1 Extended**: Ollama Format Detection for All Models with Colon
    ///
    /// **Validates: Requirements 2.2, 2.3**
    ///
    /// This property tests that ANY model with the colon format (model:tag) is
    /// detected as Ollama, regardless of the prefix. This is the universal property
    /// that should hold after the fix.
    ///
    /// **EXPECTED OUTCOME ON UNFIXED CODE**: This test MAY FAIL for gemma models
    /// **EXPECTED OUTCOME ON FIXED CODE**: This test WILL PASS for all models
    #[test]
    fn prop_ollama_format_detection_universal(model in arb_ollama_format_model()) {
        // Test detect_provider_kind returns Ollama
        let provider = detect_provider_kind(&model);
        
        prop_assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}. \
             Models with format 'model:tag' should be detected as Ollama provider.",
            model,
            provider
        );
    }
}

// ============================================================================
// Unit Tests for Specific Bug Cases
// ============================================================================

#[cfg(test)]
mod unit_tests {
    use super::*;

    /// Test specific case: gemma4:26b should be detected as Ollama
    ///
    /// **Validates: Requirements 1.1, 2.1**
    ///
    /// This is the exact case from the bug report. On unfixed code, this will
    /// incorrectly return Google provider instead of Ollama provider.
    #[test]
    fn test_gemma4_26b_is_ollama() {
        let model = "gemma4:26b";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}",
            model,
            provider
        );
    }

    /// Test specific case: gemma2:7b should be detected as Ollama
    ///
    /// **Validates: Requirements 1.2, 2.2**
    #[test]
    fn test_gemma2_7b_is_ollama() {
        let model = "gemma2:7b";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}",
            model,
            provider
        );
    }

    /// Test specific case: gemma:latest should be detected as Ollama
    ///
    /// **Validates: Requirements 2.2, 2.3**
    #[test]
    fn test_gemma_latest_is_ollama() {
        let model = "gemma:latest";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Ollama,
            "detect_provider_kind('{}') should return Ollama, not {:?}",
            model,
            provider
        );
    }

    /// Test edge case: model with multiple colons
    ///
    /// **Validates: Requirements 2.3**
    #[test]
    fn test_model_with_multiple_colons() {
        let model = "gemma:7b:instruct";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Ollama,
            "Model '{}' with colon should be detected as Ollama, not {:?}",
            model,
            provider
        );
    }

    /// Test edge case: gemini-like model with Ollama format
    ///
    /// **Validates: Requirements 2.2, 2.3**
    #[test]
    fn test_gemini_local_with_tag() {
        let model = "gemini-local:latest";
        
        let provider = detect_provider_kind(model);
        assert_eq!(
            provider,
            ProviderKind::Ollama,
            "Model '{}' with colon should be detected as Ollama, not {:?}",
            model,
            provider
        );
    }
}
