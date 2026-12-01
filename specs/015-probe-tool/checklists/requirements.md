# Specification Quality Checklist: Probe Tool

**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-01
**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No [NEEDS CLARIFICATION] markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [x] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- The three open points of the request were answered by the user before writing: probing works
  from the last run's data, probes live for the session only, and current probes are in the first
  version. No marker was needed.
- Guessed defaults, recorded under Assumptions: shortcut `P`, how the differential mode is
  entered, probes absent from the schematic image export, and probes not copied with paste.
- Interaction with specification 011 is explicit in FR-010: a probe reveals only the signal it
  names; the list and the **Math…** dialog still hide other unlabeled voltages.
