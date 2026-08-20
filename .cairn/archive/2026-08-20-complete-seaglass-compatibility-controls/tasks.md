# Tasks: Complete downstream Meteorite control compatibility

## Phase 0: Baseline

- [x] [serial] Capture focused metadata and component test baselines. r[meteorite_consumer_controls.compatibility.scenario.defaults]

## Phase 1: Implementation

- [x] [serial] Add optional accessible-label support to `Button`. r[meteorite_consumer_controls.compatibility.scenario.button]
- [x] [serial] Add optional read-only, required, change, focus, blur, and key handlers to `TextInput`. r[meteorite_consumer_controls.compatibility.scenario.input]
- [x] [serial] Add optional change handling to `Textarea`. r[meteorite_consumer_controls.compatibility.scenario.textarea]
- [x] [serial] Add positive and negative tests for normalization and disabled admission. r[meteorite_consumer_controls.compatibility.scenario.negative]

## Phase 2: Verification

- [x] [serial] Run focused tests, formatting, Clippy, Octet, metadata, and Cairn gates. r[meteorite_consumer_controls.compatibility.scenario.verification]
- [x] [serial] Sync the accepted specification, archive the change, and publish the reviewed revision. r[meteorite_consumer_controls.compatibility.scenario.verification]
