## Phase 1: Baseline and blocker isolation

- [ ] [serial] r[subwayrat_web_renderer.linkable_wasm_artifact.critical_section_negative] Record the current linked wasm failure for `nix develop ./meteorite -c cargo build --target wasm32-unknown-unknown -p rat-ratzilla`, including the unresolved `critical-section` symbols.
- [ ] [parallel] r[subwayrat_web_renderer.browser_bundle_validation.missing_tool_negative] Record the current browser bundle prerequisite failure showing Trunk or the selected bundler is unavailable in the supported validation environment.
- [ ] [parallel] r[subwayrat_web_renderer.validation_profile.stale_helper_negative] Record the stale `subwayrat/.cargo-check.sh` behavior and decide whether to rewrite it or route web validation through the root wrapper.

## Phase 2: Wasm link fix

- [ ] [serial] r[subwayrat_web_renderer.linkable_wasm_artifact] Add the wasm-compatible `critical-section` implementation or remove the dependency feature path that requires unresolved critical-section symbols.
- [ ] [parallel] r[subwayrat_web_renderer.linkable_wasm_artifact.scenario] Verify `nix develop ./meteorite -c cargo build --target wasm32-unknown-unknown -p rat-ratzilla` succeeds from the repository root.
- [ ] [parallel] r[subwayrat_web_renderer.linkable_wasm_artifact.critical_section_negative] Add a regression check, dependency assertion, or validation diagnostic that fails closed if the wasm critical-section backend is missing again.

## Phase 3: Browser bundle validation

- [ ] [serial] r[subwayrat_web_renderer.browser_bundle_validation] Add Trunk or the selected browser bundler to the maintained dev shell or repository validation wrapper.
- [ ] [parallel] r[subwayrat_web_renderer.browser_bundle_validation.scenario] Verify the checked-in `subwayrat/crates/rat-ratzilla/Trunk.toml` and `index.html` produce a browser-loadable bundle artifact.
- [ ] [parallel] r[subwayrat_web_renderer.browser_bundle_validation.missing_tool_negative] Add or document the negative prerequisite diagnostic for a missing bundler.

## Phase 4: Validation profile and evidence

- [ ] [serial] r[subwayrat_web_renderer.validation_profile] Add a stable Subwayrat web validation profile that runs wasm typecheck, linked wasm build, browser bundle build, and native `rat-ratzilla` smoke tests without hard-coded Nix store paths.
- [ ] [parallel] r[subwayrat_web_renderer.validation_profile.scenario] Verify the profile passes in the supported environment.
- [ ] [parallel] r[subwayrat_web_renderer.validation_profile.stale_helper_negative] Verify stale helper paths are reported as tooling blockers or are no longer used by web validation.
- [ ] [serial] r[subwayrat_web_renderer.accurate_web_evidence_status] Update `docs/subwayrat-web-renderer.md` and `docs/workspace-validation.md` with separated typecheck/link/bundle/native-smoke evidence.
- [ ] [parallel] r[subwayrat_web_renderer.accurate_web_evidence_status.scenario] Verify evidence marks the Ratzilla browser renderer as working only after link and bundle gates pass.
- [ ] [serial] [depends:verification] Run focused Cairn validation/gates or the closest available lifecycle checks for this change package.
