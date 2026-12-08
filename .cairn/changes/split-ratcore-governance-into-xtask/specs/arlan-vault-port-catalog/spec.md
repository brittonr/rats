# Arlan Vault Port Catalog Specification Delta

## Purpose

Records the accepted ownership split: the catalog stays in Ratcore because the
public built-in showcase fixture catalog derives its Vault fixtures from it.

## MODIFIED Requirements

### Requirement: Bounded effect-port ownership contract

r[arlan_vault_port_catalog.contract] Every port row MUST name finite semantic inputs and state, explicit elapsed-time and entropy inputs, logical interactions, resource and capability facts, reduced-motion behavior, renderer degradation, authority owner, and required evidence; Ratcore MUST contain only pure bounded semantics and renderer/application shells MUST own measurement, paint, resources, scheduling, and effects. Ratcore MUST retain the catalog because the public built-in showcase fixture catalog derives its 39 Vault fixtures from it, and no renderer, application, or `rats-verify` dependency may enter the catalog.

#### Scenario: Ambient renderer authority cannot enter Ratcore

r[arlan_vault_port_catalog.contract.scenario]
- GIVEN a proposed shared model reads a clock or RNG, acquires media, shapes text, accesses DOM/Canvas/WebGL/CSS/SVG/Ratatui/terminal state, performs I/O, stores a renderer handle, or executes an application effect
- WHEN the row or dependency boundary is validated
- THEN it MUST be rejected before implementation and the relevant renderer or application owner MUST be named.
