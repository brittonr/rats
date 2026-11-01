# Animation Runtime Specification Delta

## ADDED Requirements

### Requirement: Platform motion preference sources

r[animation_runtime.preference_sources] Each maintained shell SHALL observe the platform reduced-motion preference outside `view` or `render` and SHALL deliver it as a message that selects an existing `AnimationReducedMotionPolicy`. Meteorite SHALL observe the `prefers-reduced-motion` media query. The Ratatui showcase SHALL observe the launching environment because terminal hosts expose no standard preference API. Iced SHALL probe its platform setting in a startup task. A renderer SHALL NOT read the preference during drawing.

#### Scenario: Reduced observation selects a reduced policy

r[animation_runtime.preference_sources.scenario]
- GIVEN a platform observation reporting reduced motion
- WHEN the shell reduces the resulting message
- THEN the model MUST select a reduced policy such as snap or no-op
- AND the Ratatui showcase MUST drop its animation-timer subscription
- AND a full-motion observation MUST keep the normal policy
- AND no view or render body MUST read the platform preference
