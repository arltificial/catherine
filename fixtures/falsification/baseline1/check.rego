// ARM (i), REGO HALF — NAMED, NOT EXECUTED (catherine-abx).
//
// `opa` is not installed in this environment; the ticket forbids installing
// software. Per the E4 honesty rule this half is recorded as
// cited-but-not-executed and caps every conclusion that would depend on it:
// the ledger entry records which defects the EXECUTED half of arm (i)
// (fixtures/falsification/baseline1/trace_checker.py + corpus-doc.schema.json)
// caught, and treats arm (i) detections as the executed half's detections only.
//
// The policy encodes the same four corpus claims as deny rules over the
// merged spec+impl instance (input shape: {"rows": {...}, "tables": {...},
// "xview": [<equation claims from the two xview docs>]}):
//
//   deny[msg] {                                     # D1: round trip + core laws
//     eq := input.xview[_]; lead := eq.lhs[0]
//     some c; start := input.tables[lead][c]
//     lhs := fold_path(eq.lhs, c); rhs := eq.rhs.count == 0 ? c : fold_path(eq.rhs, c)
//     lhs != rhs
//     msg := sprintf("violation eq: row %s: lhs=%s rhs=%s", [c, lhs, rhs])
//   }
//   deny[msg] {                                     # D2: post = next.pre
//     some t; t2 := input.tables.next[t]
//     input.tables.pre[t2] != input.tables.post[t]
//     msg := sprintf("violation transition: row %s: next.pre=%s post=%s",
//                    [t, input.tables.pre[t2], input.tables.post[t]])
//   }
//   deny[msg] {                                     # D3: closed coverage, disjoint
//     some d; not covered(d); msg := sprintf("violation coverage: %s uncovered", [d])
//   }
//   deny[msg] {
//     some c; input.tables.spec_owner[c] != input.tables.impl_owner[c]
//     msg := sprintf("violation provenance: row %s: spec=%s impl=%s",
//                    [c, input.tables.spec_owner[c], input.tables.impl_owner[c]])
//   }
//
// fold_path is inlined as nested helper rules in a real policy (Rego has no
// variadic fold); the spellings above record the claim shapes for the run
// that would have executed them. Never recorded as a detection.
package catherine_abx

default allow = true

deny[msg] {
  eq := input.xview[_]
  c := input.changes[_]
  lhs := path_value(eq.lhs, c)
  rhs := count(eq.rhs) == 0 ? c : path_value(eq.rhs, c)
  lhs != rhs
  msg := sprintf("violation eq: row %s: lhs=%s rhs=%s", [c, lhs, rhs])
}

deny[msg] {
  t := input.transitions[_]
  t2 := input.tables.next[t]
  input.tables.pre[t2] != input.tables.post[t]
  msg := sprintf("violation transition: row %s: next.pre=%s post=%s",
                 [t, input.tables.pre[t2], input.tables.post[t]])
}

deny[msg] {
  d := input.deploy_targets[_]
  not target_covered(d)
  msg := sprintf("violation coverage: %s uncovered", [d])
}

deny[msg] {
  c := input.changes[_]
  input.tables.spec_owner[c] != input.tables.impl_owner[c]
  msg := sprintf("violation provenance: row %s: spec=%s impl=%s",
                 [c, input.tables.spec_owner[c], input.tables.impl_owner[c]])
}

target_covered(d) { input.tables.canary_inj[_] == d }
target_covered(d) { input.tables.staged_inj[_] == d }
target_covered(d) { input.tables.prod_inj[_] == d }

path_value(path, x) = v {
  count(path) == 1
  v := input.tables[path[0]][x]
}
path_value(path, x) = v {
  count(path) > 1
  v := path_value(array_slice(path, 1, count(path)), input.tables[path[0]][x])
}
