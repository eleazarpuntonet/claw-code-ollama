# Implementation Plan

- [x] 1. Write bug condition exploration test
  - **Property 1: Bug Condition** - Ollama Format Detection with Gemma Prefix
  - **CRITICAL**: This test MUST FAIL on unfixed code - failure confirms the bug exists
  - **DO NOT attempt to fix the test or the code when it fails**
  - **NOTE**: This test encodes the expected behavior - it will validate the fix when it passes after implementation
  - **GOAL**: Surface counterexamples that demonstrate the bug exists
  - **Scoped PBT Approach**: Scope the property to concrete failing cases: models with `:` character AND "gemma" prefix
  - Test that `metadata_for_model("gemma4:26b")` returns Ollama metadata (not Google metadata)
  - Test that `metadata_for_model("gemma2:7b")` returns Ollama metadata (not Google metadata)
  - Test that `detect_provider_kind("gemma4:26b")` returns `ProviderKind::Ollama` (not `ProviderKind::Google`)
  - Property: For all models with format `model:tag` (contains `:`), `metadata_for_model` SHALL return `ProviderKind::Ollama`
  - Run test on UNFIXED code
  - **EXPECTED OUTCOME**: Test FAILS (this is correct - it proves the bug exists)
  - Document counterexamples found to understand root cause
  - Mark task complete when test is written, run, and failure is documented
  - _Requirements: 1.1, 1.2, 1.3, 2.1, 2.2, 2.3_

- [x] 2. Write preservation property tests (BEFORE implementing fix)
  - **Property 2: Preservation** - Non-Ollama Model Detection
  - **IMPORTANT**: Follow observation-first methodology
  - Observe behavior on UNFIXED code for non-buggy inputs (models WITHOUT `:` character)
  - Test Google models: `metadata_for_model("gemini-flash")` returns Google metadata
  - Test Google models: `metadata_for_model("gemini-pro")` returns Google metadata
  - Test xAI models: `metadata_for_model("grok-3")` returns xAI metadata
  - Test Claude models: `metadata_for_model("claude-sonnet-4-6")` returns ClawApi metadata
  - Test Ollama non-conflicting models: `metadata_for_model("llama3.2:7b")` returns Ollama metadata
  - Property: For all models WITHOUT `:` character, `metadata_for_model` SHALL return the same provider as before the fix
  - Write property-based tests capturing observed behavior patterns from Preservation Requirements
  - Property-based testing generates many test cases for stronger guarantees
  - Run tests on UNFIXED code
  - **EXPECTED OUTCOME**: Tests PASS (this confirms baseline behavior to preserve)
  - Mark task complete when tests are written, run, and passing on unfixed code
  - _Requirements: 3.1, 3.2, 3.3, 3.4_

- [x] 3. Fix for Ollama model detection with Gemma prefix

  - [x] 3.1 Implement the fix in `crates/api/src/providers/mod.rs`
    - Reorder detection logic in `metadata_for_model` function
    - Move the Ollama format check (`if lower.contains(':')`) to occur BEFORE the `gemini` prefix check
    - Ensure that any model with `:` character is immediately identified as Ollama
    - Keep all existing prefix checks for Google, xAI, Claude, and OpenAI models unchanged
    - Maintain the existing list of Ollama-specific prefixes as fallback
    - _Bug_Condition: isBugCondition(input) where input.modelName CONTAINS ':' AND (input.modelName STARTS_WITH 'gemma' OR input.modelName STARTS_WITH 'gemini') AND input.ollamaBaseUrl IS_CONFIGURED_
    - _Expected_Behavior: For any model name that contains the `:` character, metadata_for_model SHALL return ProviderKind::Ollama with correct Ollama metadata_
    - _Preservation: For any model name that does NOT contain the `:` character, metadata_for_model SHALL produce exactly the same provider detection result as the original function_
    - _Requirements: 1.1, 1.2, 1.3, 2.1, 2.2, 2.3, 2.4, 3.1, 3.2, 3.3, 3.4_

  - [x] 3.2 Verify bug condition exploration test now passes
    - **Property 1: Expected Behavior** - Ollama Format Detection with Gemma Prefix
    - **IMPORTANT**: Re-run the SAME test from task 1 - do NOT write a new test
    - The test from task 1 encodes the expected behavior
    - When this test passes, it confirms the expected behavior is satisfied
    - Run bug condition exploration test from step 1
    - **EXPECTED OUTCOME**: Test PASSES (confirms bug is fixed)
    - _Requirements: 2.1, 2.2, 2.3_

  - [x] 3.3 Verify preservation tests still pass
    - **Property 2: Preservation** - Non-Ollama Model Detection
    - **IMPORTANT**: Re-run the SAME tests from task 2 - do NOT write new tests
    - Run preservation property tests from step 2
    - **EXPECTED OUTCOME**: Tests PASS (confirms no regressions)
    - Confirm all tests still pass after fix (no regressions)

- [-] 4. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.
