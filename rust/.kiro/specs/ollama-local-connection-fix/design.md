# Ollama Local Connection Fix - Bugfix Design

## Overview

The application incorrectly routes requests to Google API when a user configures an Ollama model with the `model:tag` format (e.g., `gemma4:26b`) and sets `OLLAMA_BASE_URL`. The root cause is in the provider detection logic in `crates/api/src/providers/mod.rs`, where prefix-based detection (checking if model starts with "gemma") occurs before format-based detection (checking for `:` character). This causes models like `gemma4:26b` to be incorrectly identified as Google models instead of Ollama models.

The fix involves reordering the detection logic to prioritize format-based detection (the presence of `:` in the model name) over prefix-based detection, ensuring that any model with the `model:tag` format is correctly identified as an Ollama model.

## Glossary

- **Bug_Condition (C)**: The condition that triggers the bug - when a model name contains the `:` character (Ollama format) but also matches a Google model prefix (like "gemma")
- **Property (P)**: The desired behavior - models with `model:tag` format should be detected as Ollama and use `OLLAMA_BASE_URL`
- **Preservation**: Existing provider detection for non-Ollama models (Google, xAI, Claude, OpenAI) must remain unchanged
- **metadata_for_model**: The function in `crates/api/src/providers/mod.rs` that determines which provider to use based on model name
- **detect_provider_kind**: The function that returns the `ProviderKind` enum value for a given model
- **ProviderKind**: Enum representing different API providers (ClawApi, Xai, OpenAi, Google, Ollama)

## Bug Details

### Bug Condition

The bug manifests when a user specifies a model name that contains the `:` character (Ollama's `model:tag` format) AND the model name prefix matches a known Google model prefix (like "gemma"). The `metadata_for_model` function checks for Google model prefixes before checking for the Ollama format indicator (`:`), causing incorrect provider detection.

**Formal Specification:**
```
FUNCTION isBugCondition(input)
  INPUT: input of type ModelConfiguration
  OUTPUT: boolean
  
  RETURN input.modelName CONTAINS ':'
         AND (input.modelName STARTS_WITH 'gemma' OR input.modelName STARTS_WITH 'gemini')
         AND input.ollamaBaseUrl IS_CONFIGURED
         AND NOT requestSentToOllamaServer(input)
END FUNCTION
```

### Examples

- **Example 1**: Model `gemma4:26b` with `OLLAMA_BASE_URL="http://localhost:18789/v1"` → Incorrectly connects to `https://generativelanguage.googleapis.com/v1beta/openai/chat/completions` (Google API) instead of `http://localhost:18789/v1/chat/completions` (Ollama)

- **Example 2**: Model `gemma2:7b` with `OLLAMA_BASE_URL="http://localhost:11434/v1"` → Incorrectly detected as Google provider, ignores `OLLAMA_BASE_URL`

- **Example 3**: Model `qwen2.5-coder:7b` with `OLLAMA_BASE_URL` → Correctly detected as Ollama (no prefix conflict)

- **Edge Case**: Model `gemini-flash` without `:` → Should correctly detect as Google (preservation requirement)

## Expected Behavior

### Preservation Requirements

**Unchanged Behaviors:**
- Google models without `:` character (like `gemini-flash`, `gemini-pro`, `gemini-exp`) must continue to be detected as Google provider
- xAI models (like `grok-3`, `grok-mini`) must continue to be detected as xAI provider
- Claude models (like `claude-sonnet-4-6`, `opus`, `haiku`) must continue to be detected as ClawApi provider
- OpenAI models must continue to be detected as OpenAI provider
- Ollama models with common prefixes (like `llama3.2:7b`, `qwen2.5-coder:7b`, `deepseek-r1:7b`) must continue to work correctly

**Scope:**
All model names that do NOT contain the `:` character should be completely unaffected by this fix. This includes:
- All Google model aliases and full names without tags
- All xAI model names
- All Claude model names
- All OpenAI model names

## Hypothesized Root Cause

Based on the bug description and code analysis, the root cause is in the `metadata_for_model` function in `crates/api/src/providers/mod.rs`:

1. **Incorrect Detection Order**: The function checks for Google model prefixes (`gemini`, `gemma`) BEFORE checking for the Ollama format indicator (`:` character)
   - Line ~220: `if lower.starts_with("gemini")` is evaluated before the Ollama format check
   - Line ~213: The Ollama detection block checks for `:` but comes AFTER the gemini check in the current code flow

2. **Prefix Collision**: The prefix "gemma" matches both Google's Gemma models AND Ollama's Gemma models
   - Google: `gemini-flash`, `gemini-pro` (no `:`)
   - Ollama: `gemma4:26b`, `gemma2:7b` (with `:`)

3. **Format Indicator Ignored**: The presence of `:` is a definitive indicator of Ollama format, but it's checked too late in the detection logic

4. **Base URL Configuration Ignored**: Even when `OLLAMA_BASE_URL` is configured, the incorrect provider detection causes the system to use Google's default base URL

## Correctness Properties

Property 1: Bug Condition - Ollama Format Detection

_For any_ model name that contains the `:` character (Ollama's `model:tag` format), the fixed `metadata_for_model` function SHALL return `ProviderKind::Ollama` with the correct Ollama metadata (including `OLLAMA_BASE_URL` environment variable), regardless of any prefix matches with other providers.

**Validates: Requirements 2.1, 2.2, 2.3, 2.4**

Property 2: Preservation - Non-Ollama Model Detection

_For any_ model name that does NOT contain the `:` character, the fixed `metadata_for_model` function SHALL produce exactly the same provider detection result as the original function, preserving all existing behavior for Google, xAI, Claude, and OpenAI models.

**Validates: Requirements 3.1, 3.2, 3.3, 3.4**

## Fix Implementation

### Changes Required

Assuming our root cause analysis is correct:

**File**: `crates/api/src/providers/mod.rs`

**Function**: `metadata_for_model`

**Specific Changes**:
1. **Reorder Detection Logic**: Move the Ollama format check (`:` character detection) to occur BEFORE any prefix-based checks
   - Move the block starting at line ~213 (`if lower.contains(':')`) to the beginning of the detection logic
   - This ensures format-based detection takes precedence over prefix-based detection

2. **Prioritize Format Over Prefix**: Ensure that the presence of `:` in the model name immediately returns Ollama metadata
   - Check for `:` character first, before checking `starts_with("gemini")`, `starts_with("gemma")`, etc.

3. **Preserve Existing Prefix Checks**: Keep all existing prefix checks for Google, xAI, Claude, and OpenAI models
   - These checks should only apply to models WITHOUT the `:` character
   - No changes needed to the actual prefix matching logic

4. **Maintain Ollama Prefix List**: Keep the existing list of Ollama-specific prefixes as a fallback
   - Prefixes like `llama`, `mistral`, `qwen`, `phi`, `deepseek`, `codellama`, `vicuna`, `orca`, `wizardlm`
   - These remain useful for Ollama models that might not follow the `model:tag` format

5. **No Changes to OpenAiCompatClient**: The `OpenAiCompatClient` in `crates/api/src/providers/openai_compat.rs` already correctly reads `OLLAMA_BASE_URL` via the `read_base_url` function
   - The bug is purely in provider detection, not in the client implementation

## Testing Strategy

### Validation Approach

The testing strategy follows a two-phase approach: first, surface counterexamples that demonstrate the bug on unfixed code, then verify the fix works correctly and preserves existing behavior.

### Exploratory Bug Condition Checking

**Goal**: Surface counterexamples that demonstrate the bug BEFORE implementing the fix. Confirm or refute the root cause analysis. If we refute, we will need to re-hypothesize.

**Test Plan**: Write unit tests that call `metadata_for_model` and `detect_provider_kind` with various Ollama-format model names. Run these tests on the UNFIXED code to observe failures and confirm the root cause.

**Test Cases**:
1. **Gemma Ollama Model Test**: Call `metadata_for_model("gemma4:26b")` and assert it returns Ollama metadata (will fail on unfixed code, returning Google metadata)
2. **Gemma2 Ollama Model Test**: Call `metadata_for_model("gemma2:7b")` and assert it returns Ollama metadata (will fail on unfixed code)
3. **Gemini-like Ollama Model Test**: Call `metadata_for_model("gemini-local:latest")` if such models exist (will fail on unfixed code)
4. **Provider Kind Detection Test**: Call `detect_provider_kind("gemma4:26b")` and assert it returns `ProviderKind::Ollama` (will fail on unfixed code, returning `ProviderKind::Google`)

**Expected Counterexamples**:
- `metadata_for_model("gemma4:26b")` returns Google metadata instead of Ollama metadata
- Possible causes: prefix check for "gemma" occurs before format check for `:`, incorrect detection order

### Fix Checking

**Goal**: Verify that for all inputs where the bug condition holds, the fixed function produces the expected behavior.

**Pseudocode:**
```
FOR ALL modelName WHERE isBugCondition(modelName) DO
  metadata := metadata_for_model_fixed(modelName)
  ASSERT metadata.provider == ProviderKind::Ollama
  ASSERT metadata.base_url_env == "OLLAMA_BASE_URL"
END FOR
```

### Preservation Checking

**Goal**: Verify that for all inputs where the bug condition does NOT hold, the fixed function produces the same result as the original function.

**Pseudocode:**
```
FOR ALL modelName WHERE NOT isBugCondition(modelName) DO
  ASSERT metadata_for_model_original(modelName) = metadata_for_model_fixed(modelName)
END FOR
```

**Testing Approach**: Property-based testing is recommended for preservation checking because:
- It generates many test cases automatically across the input domain
- It catches edge cases that manual unit tests might miss
- It provides strong guarantees that behavior is unchanged for all non-buggy inputs

**Test Plan**: Observe behavior on UNFIXED code first for non-Ollama models, then write property-based tests capturing that behavior.

**Test Cases**:
1. **Google Model Preservation**: Observe that `metadata_for_model("gemini-flash")` returns Google metadata on unfixed code, then write test to verify this continues after fix
2. **xAI Model Preservation**: Observe that `metadata_for_model("grok-3")` returns xAI metadata on unfixed code, then write test to verify this continues after fix
3. **Claude Model Preservation**: Observe that `metadata_for_model("claude-sonnet-4-6")` returns ClawApi metadata on unfixed code, then write test to verify this continues after fix
4. **Ollama Non-Conflicting Models Preservation**: Observe that `metadata_for_model("llama3.2:7b")` returns Ollama metadata on unfixed code, then write test to verify this continues after fix

### Unit Tests

- Test `metadata_for_model` with Ollama-format models containing `:` character
- Test `metadata_for_model` with Google models without `:` character
- Test `detect_provider_kind` with various model names
- Test edge cases (empty string, models with multiple `:` characters, models with `:` at the beginning or end)

### Property-Based Tests

- Generate random model names with `:` character and verify they are detected as Ollama
- Generate random model names without `:` character and verify detection matches original behavior
- Generate random combinations of prefixes and suffixes to test detection robustness
- Test that all models with `:` character use `OLLAMA_BASE_URL` environment variable

### Integration Tests

- Test full API client creation with Ollama-format models and verify correct base URL is used
- Test actual HTTP requests to verify they are sent to the correct endpoint (Ollama vs Google)
- Test configuration reading to verify `OLLAMA_BASE_URL` is correctly applied
- Test that error messages correctly identify the provider when connection fails
