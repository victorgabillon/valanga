.. _valanga-public-api-entrypoints:

Public API
============

Find the interface for the job you want to do. Each source link opens the real
signature and its docstring for this documentation revision. Begin with the
:doc:`take-away tutorial <your_game>` for a complete implementation.

Describe a position
---------------------

``State``
  ``tag`` identifies the position; ``is_game_over()`` reports completion;
  ``pprint()`` returns readable text.
  :source:`Definition <src/valanga/game.py>`.

``HasTurn[RoleT]`` / ``TurnState[RoleT]``
  A hashable acting role, with or without the rest of the state interface.
  ``Color`` supplies White/Black roles; ``SoloRole`` and ``SOLO`` support puzzles.
  :source:`Definitions <src/valanga/game.py>`.

``BranchKeyGeneratorP[KeyT]``
  A lazy/resettable iterator with ``all_generated_keys``, ``get_all()``,
  ``more_than_one()`` and ``copy_with_reset()``. Keys are hashable.
  :source:`Definition <src/valanga/game.py>`.

Apply moves
-------------

``Dynamics[StateT]``
  ``legal_actions(state)``, ``step(state, action)``, ``action_name`` and
  ``action_from_name``. The state type is preserved by the transition.
  :source:`Definition <src/valanga/dynamics.py>`.

``Transition[StateT]``
  ``next_state``, optional ``modifications``, ``is_over``, optional
  ``over_event`` and a domain-specific ``info`` mapping.
  :source:`Definition <src/valanga/dynamics.py>`.

``ReversibleDynamics[StateT, UndoT]``
  A current ``state``, legal actions, ``push(action) -> UndoT`` and
  ``pop(undo)`` with matching name conversions. Optional for mutable engines.
  :source:`Definition <src/valanga/reversible_dynamics.py>`.

Describe results and estimates
--------------------------------

``Outcome`` / ``OverEvent[RoleT]``
  Outcome, termination reason and optional winning role. Use explicit
  ``is_success()``, ``is_over()`` or role-aware helpers, never truthiness.
  :source:`Definitions <src/valanga/over_event.py>`.

``Value`` / ``Certainty``
  Import from ``valanga.evaluations``. A score and certainty level, with optional
  ``over_event`` and action-key ``line``. These data classes do not compute values.
  :source:`Definitions <src/valanga/evaluations.py>`.

``EvalItem[StateT]``
  Exposes a ``state`` and optional ``state_representation`` to an evaluator.
  :source:`Definition <src/valanga/evaluations.py>`.

Connect an evaluator or selector
----------------------------------

``ContentRepresentation[StateT, EvalIn]``
  ``get_evaluator_input(state)`` returns the input your evaluator understands.
  :source:`Definition <src/valanga/represention_for_evaluation.py>`.

``RepresentationFactory[StateT, EvalIn, StateModT]``
  Builds representations from a state or updates them using modifications.
  :source:`Definition <src/valanga/representation_factory.py>`.

``BranchSelector[StateT]`` / ``Recommendation`` / ``BranchPolicy``
  Import from ``valanga.policy``. Describe a recommendation and optional
  branch probabilities/evaluations; the search or policy implementation is external.
  :source:`Definitions <src/valanga/policy.py>`.

``PlayerProgressMessage``
  A Color-specific progress message, separate from generic acting roles.
  :source:`Definition <src/valanga/progress_messsage.py>`.

.. _checkpoint-interfaces:

Checkpoint interfaces
-----------------------

``StateCheckpointCodec[StateT]``
  Dump and load a whole-state reference. :source:`Definition <src/valanga/checkpoints.py>`.

``StateCheckpointSummaryCodec[StateT]`` / ``CheckpointStateSummary``
  Optional cheap tag/terminal metadata. :source:`Definitions <src/valanga/checkpoints.py>`.

``IncrementalStateCheckpointCodec[StateT, AnchorRefT, DeltaRefT, BranchRefT]``
  Anchor and parent/delta reconstruction. :source:`Definition <src/valanga/checkpoints.py>`.

``StateFromTagResolver[StateT, TagT]``
  Reconstruction from a hashable tag where the domain supports it.
  :source:`Definition <src/valanga/checkpoints.py>`.

Read :doc:`saving and restoring a state <checkpoints>` before choosing a codec.
Persistence policies and game-specific serialization remain with their consumers.

Source and version scope
--------------------------

This reference links source without importing the runtime during documentation
builds. Python runtime and typing tests validate behavior separately. The
:doc:`native Rust guide <native_rust>` and :doc:`shared contract <../specs/game-core-v1>`
describe the independently versioned native implementation and its supported scope.
