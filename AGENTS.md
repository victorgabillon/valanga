# Working in Valanga

Valanga defines small, dependency-free game protocols and shared types.
Before extending a protocol, identify a concrete producer and consumer.
Keep game rules, tree storage and tensor machinery in their respective packages.

- Trace the public [state](src/valanga/game.py), [dynamics](src/valanga/dynamics.py)
  or [checkpoint](src/valanga/checkpoints.py) contract. Check the narrowest
  existing protocol that can express the caller's requirement.
  Put optional capabilities on small protocols rather than burden every game:
  `ReversibleDynamics` keeps undo-token relationships separate from `Dynamics`.
  In [native contracts](rust/src/lib.rs), `Status::Active` and `Status::Terminal`
  are alternatives and `Score::new` rejects nonfinite values. Preserve those
  construction guarantees rather than making consumers repeat validation.
- A new method on a structural protocol affects every implementation. Show
  one supported caller and one use that must still fail. Check bounds,
  variance, state/transition relationships and undo-token identity as relevant.
- Update the [positive](tests/typing/protocols.py) and
  [negative](tests/typing/invalid.py) examples together. The `typecheck` Tox
  environment runs both mypy and Pyright and checks expected failures.
  Keep diagnostic markers meaningful.
- Test [runtime annotations](tests/test_runtime_annotations.py) when changing
  imports or deferred annotations. Type-check success alone cannot establish
  runtime import safety.

## Review and validation

Use the [Tox environments](pyproject.toml) and [CI](.github/workflows/ci.yaml)
for runtime, lint and dual-checker validation. Identify whether evidence covers
this source tree or an installed wheel; structural typing does not verify game
rules or checkpoint contents. Keep public imports safe for annotation readers.
Preserve scientific provenance and frozen consumers when changing a contract.
Prefer a smaller protocol over speculative compatibility layers; retire obsolete
contracts only after identifying their callers and retained scientific inputs.

## Dependency maintenance

[Dependabot](.github/dependabot.yml) proposes monthly grouped updates; security
fixes follow repository settings independently. Review scientific and internal
library changes explicitly; never update frozen consumers or automerge them.
Keep Ruff revisions in pre-commit, project extras and Tox aligned. Dependabot
can rewrite matching duplicate pins in embedded Tox configuration. Verify Tox
minimum versions, workflow shell pins, documentation requirements, hooks and
constraints explicitly; bot proposals do not establish coherent tool identities.
Whole-repository Ruff checks in Tox and pre-commit must remain non-mutating.

Use `increase-if-necessary` for pip proposals: exact tool pins remain eligible
for updates, while an already compatible runtime range keeps its supported
minimum. Raising a minimum requires an identified consumer or compatibility need.

## Bilingual capability maintenance

For a Python or Rust behavior/API change, follow [CONTRIBUTING.md](CONTRIBUTING.md)
and the owned [capability inventory](specs/capabilities.json). Run the affected
shared fixture in both languages; preserve independent oracles. A new public
contract, enum case, game or export requires an explicit support decision, domain,
numerical limits and evidence. Do not repair parity by changing scientific meaning.
Record the first differing input/decision/state, even when final scores agree.
Keep optional dependencies optional and candidate, pinned-dependency and installed
consumer receipts distinct. [Scoped guidance](specs/AGENTS.md) explains the guard.
