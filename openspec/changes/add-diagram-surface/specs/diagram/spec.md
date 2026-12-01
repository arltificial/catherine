# diagram delta (read-only render surface)

## ADDED Requirements

### Requirement: The diagram command renders computed structure without executing checks
The system SHALL provide a read-only `diagram` command that parses and
builds a document, derives its projection rows, and renders — and SHALL
NOT execute checks, emit findings, or mutate state. A completed render is
a successful tool execution (exit 0) regardless of what `check` would
report; a parse or build refusal keeps the shared labeled error (exit 1).
A render is never a finding.

#### Scenario: A violating model still renders
- **WHEN** a document contains accepted equations that would violate under `check`
- **THEN** `diagram` exits 0 with the full render — the command never runs the checks that would produce those findings

#### Scenario: Parse refusal stays labeled
- **WHEN** the document fails to parse or build
- **THEN** the command exits with the shared labeled error naming the refusal, before any projection is derived

#### Scenario: Rendering is deterministic
- **WHEN** the same document is rendered twice with the same format
- **THEN** both outputs are byte-identical (stable, pinned iteration — no map-order leakage)

### Requirement: Rails, wires, and honest absence
The system SHALL render every declared object as a rail annotated with its
instance row count, and every declared arrow as a wire between its source
and target rails. Every declared object and arrow SHALL appear in the
render even when unpopulated: an object with 0 rows whose equations are
armed SHALL render distinctly from an unpopulated object with no armed
equations — absence is annotated, never silently clean. **Armed (of an
object): at least one accepted equation names the object as its domain
object.**

#### Scenario: Empty armed object renders distinctly
- **WHEN** an object has 0 rows and at least one accepted equation names it as domain object
- **THEN** the render marks that object as empty-and-armed, distinctly from an object that is merely empty

#### Scenario: Unpopulated objects are not dropped
- **WHEN** a declared object has 0 rows and no armed equations
- **THEN** the object still renders as a rail with its row count — the schema's shape is rendered, not only the data's

### Requirement: Islands partition the render by instance reachability
The system SHALL compute weakly-connected components over the typed
instance using the existing reachability machinery (no new analysis), and
SHALL render each component as a distinct cluster. A region that is
structurally disconnected from the rest — e.g. an object whose rows cannot
reach any other object — SHALL carry an annotated absence naming the
missing wire, not a silently merged graph. Objects with 0 rows have no
rows to travel through: they cluster by schema adjacency, the declared
arrows joining them in the schema even though no row moves.

#### Scenario: Disconnected region renders as its own cluster
- **WHEN** an object's rows cannot reach any row of any other object through the declared arrows
- **THEN** the render places that object's cluster separately and annotates the absence of a connecting wire

#### Scenario: The connected body renders as one cluster
- **WHEN** every populated object can reach every other through the declared arrows
- **THEN** the render is a single cluster with no absence annotations

#### Scenario: An all-empty instance renders by schema shape
- **WHEN** every declared object has 0 rows
- **THEN** the clusters follow schema adjacency; a schema-connected model renders one cluster of empty rails carrying the empty-state annotation, with no absence rows — emptiness is annotated, never invented into islands

### Requirement: Equations render as a legend, never as fused diagrams
The system SHALL render each accepted equation as an identified path pair
(`lhs = rhs` compositions) in a legend beside the graph, and SHALL NOT
compose equations into string diagrams, rewrite paths, or execute any
path calculus. The legend is presentation of declared text — not derived
diagram structure.

#### Scenario: Equation legend names both sides
- **WHEN** a document declares an accepted equation
- **THEN** the render's legend names the equation with both path sides spelled as arrow compositions

#### Scenario: No fusion
- **WHEN** any document is rendered
- **THEN** no equation is drawn as a diagram element — the graph contains only declared objects and arrows

### Requirement: Output formats are dot, mermaid, edges, and the JSON envelope
The system SHALL render four views of the same derived projection:
`dot` (the view intended for external rendering — all views derive from
the same projection), `mermaid` (a first-class text view), `edges` (the
parseable projection rows), and the `--json` envelope carrying the graph
payload (rails, wires, row counts, islands, and absence annotations; the
view-selection contract is the `cli` capability's). The tool SHALL NOT
shell out to a renderer — no graphviz invocation, no SVG emission;
rendering stays external. Absence annotations — islands, empty-and-armed
objects, missing-wire absences — ride along in every view as labeled
annotation rows or red-dashed note nodes — a view is never cleaner than
the artifact.

#### Scenario: JSON envelope carries the payload
- **WHEN** `diagram --json` runs on a parse-clean document
- **THEN** the envelope contains the rails with row counts, the wires, the island partition, and every absence annotation

#### Scenario: Dot renders the annotated absence
- **WHEN** an island or an empty-armed object is present
- **THEN** the dot view draws the absence as a labeled red-dashed note node — the same fact every other view carries

#### Scenario: No renderer is invoked
- **WHEN** any format is requested
- **THEN** the output is plain text produced from templates alone — no subprocess is spawned, no SVG is emitted
