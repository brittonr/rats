//! Private, test-only scene-intent evaluation fixtures.
//!
//! These values deliberately are not exported by `ratcore`; they exercise an
//! evaluation seam without creating a production graphics API.

#[path = "scene_intent_evaluation/encoding.rs"]
mod encoding;
#[path = "scene_intent_evaluation/evidence.rs"]
mod evidence;
#[path = "scene_intent_evaluation/evidence_tests.rs"]
mod evidence_tests;
#[path = "scene_intent_evaluation/hit.rs"]
mod hit;
#[path = "scene_intent_evaluation/model.rs"]
mod model;
#[path = "scene_intent_evaluation/tests.rs"]
mod tests;
#[path = "scene_intent_evaluation/validation.rs"]
mod validation;
