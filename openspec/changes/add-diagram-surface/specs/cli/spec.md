# cli delta (diagram command surface)

## ADDED Requirements

### Requirement: `catherine diagram` joins the command surface
The system SHALL provide `catherine diagram <model.ct.json>` as part of
the command surface: it parses and builds the document, derives the
`diagram` capability's projection, and renders one text view — human-
readable by default, a genesis-vibes JSON envelope under `--json`. The
rendered view is selected by `--format dot|mermaid|edges` (default
`dot`); `--format` combined with `--json` is a labeled usage error
(exit 2) — the envelope carries the projection itself, never a rendered
text view. A completed render exits 0; a parse or build refusal keeps
the shared labeled error (exit 1). The command never executes checks;
the behavior depth is the `diagram` capability's.

#### Scenario: Diagram envelope acceptance
- **WHEN** an agent runs `catherine diagram slice.ct.json --json` on a
  parse-clean document
- **THEN** the envelope carries the projection — rails with row counts,
  wires, the island partition, and every absence annotation — and the
  command exits 0

#### Scenario: Rendered view selected without the envelope
- **WHEN** `catherine diagram slice.ct.json --format mermaid` runs on a
  parse-clean document
- **THEN** the mermaid text view prints and the command exits 0

#### Scenario: Format and envelope are mutually exclusive
- **WHEN** the command is invoked with both `--format dot` and `--json`
- **THEN** it is a labeled usage error (exit 2) — never a silently
  ignored flag
