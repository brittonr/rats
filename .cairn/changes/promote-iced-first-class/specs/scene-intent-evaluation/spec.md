# Scene Intent Evaluation Specification Delta

## Purpose

Keeps the two-consumer gate meaningful now that Iced is a maintained renderer without a scene adapter.

## MODIFIED Requirements

### Requirement: Two-maintained-consumer gate

r[scene_intent_evaluation.consumer_gate] A scene-intent implementation MAY be promoted only when at least two maintained renderer targets demonstrate a concrete need for the same bounded operations and evidence shows expected semantic-geometry reuse outweighs adapter, dependency, accessibility, precision, and maintenance cost.

#### Scenario: One consumer is insufficient alone

r[scene_intent_evaluation.consumer_gate.scenario]
- GIVEN one maintained renderer can consume a candidate scene and Iced, also maintained, has no scene adapter or demonstrated need
- WHEN promotion is evaluated
- THEN the gate MUST remain unsatisfied unless another maintained renderer has concrete evidenced need, Iced counts only when it demonstrates its own concrete need for the same bounded operations, and hypothetical future consumers MUST NOT count.
