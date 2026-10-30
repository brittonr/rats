# Backend Neutral Input Specification Delta

## Purpose

Treats Iced events like the other maintained adapters' events.

## MODIFIED Requirements

### Requirement: Physical event normalization remains adapter-owned

r[backend_neutral_input.adapters] Crossterm, Ratzilla, DOM/Dioxus, and Iced events MUST be normalized only in their declared adapters, which MUST report unsupported event kind, composition, repeat, modifier, location, or backend capability instead of fabricating logical facts.

#### Scenario: Unsupported composition does not become a shortcut

r[backend_neutral_input.adapters.scenario]
- GIVEN a browser or graphical event is composing text, repeating under a rejected policy, or carries an unsupported key/modifier
- WHEN normalization runs
- THEN the adapter MUST return a typed unsupported diagnostic, preserve pending reusable state according to the accepted reducer contract, and MUST NOT emit a guessed logical shortcut.
