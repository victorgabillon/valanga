Valanga public API entrypoints
==============================

This is a curated source reference, not an automatically generated inventory of
private modules. Follow the linked definitions for signatures and docstrings.
The documentation builder does not import these modules or mock missing scientific
dependencies. Existing runtime/typing/installed-package CI validates imports and
behavior separately; a successful prose build does not replace those checks.

``State / HasTurn / TurnState``
  Structural game/role protocols.
  :source:`Source <src/valanga/game.py>`.

``Dynamics / Transition``
  Game transitions, state and modification relationships.
  :source:`Source <src/valanga/dynamics.py>`.

``Value / Certainty / EvalItem``
  Scores, certainty and evaluation interfaces; no backup engine.
  :source:`Source <src/valanga/evaluations.py>`.

``checkpoint codecs``
  Full and incremental domain-state checkpoint protocols.
  :source:`Source <src/valanga/checkpoints.py>`.
