# Development policy

1. **Test-first, always.** The test is written or adjusted before or with the implementation. Code never lands bare.
2. **Cheapest layer first.** Decide which test layer sees the behavior (see [testing.md](testing.md)) and write it there and only there.
3. **Refactor for testability.** If a behavior can only be verified at an expensive layer, refactor first: introduce seams, ports and pure state. Modularity is the consequence, not a separate initiative.
4. **Warnings at root cause.** Fix the warning, not the symptom. Filters only narrow and carry a removal trigger comment.
5. **Explicit over implicit.** Declare effects at the boundary. Validate degenerate inputs before arithmetic.
6. **Dead code is deleted**, never commented out.
7. **Fixes outlive the incident.** One definition per repeated constant. Derive what upstream controls. Pattern-driven edits fail loud when the input drifts.
8. **Class knowledge lives in shared artifacts.** Put the lesson in this repo's docs, not only in a local comment.
9. **Domain-true lint findings get a recorded escape.** Name the domain reason at the site.
10. **Safety rules enumerate input positions.** A rule that names positions is verified at each position, not only at the call site.
11. **Split on a named seam, gate the ceiling.** Keep each source file at or below 500 lines. Split by responsibility (data types, core logic, state, formatting, view, dispatch) when the ceiling or file growth triggers. Core must not import the view layer. `tools/check_repo.py` enforces the ceiling.
12. **API shape: options struct, one guarded entry point.** Optional dimensions become one options struct, not a set of entry points. One validation entry point guards an operation and production calls it.
13. **Prefer a gate over prose.** Where a rule is mechanically checkable, encode it as a recipe or a gate and reference the gate from docs.
14. **Craft Anything is the workflow tool.** Development must use craft-anything (`craft-anything-cli` or its MCP tools) to study the Windows Calculator reference and check builds against reference evidence before calling a slice done. It is required, not optional.

The view boundary: calculator logic, input mapping, formatting and state transitions live in pure Rust modules. The egui layer only reads state and forwards events. This keeps core behavior testable without a display.
