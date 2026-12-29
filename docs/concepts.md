# Concepts and ownership

A game knows its rules. A search algorithm wants to ask which moves are possible
and what each move does. Valanga describes the small interfaces they share,
without making either implementation depend on the other.

Start with [the runnable take-away game](your_game.md) if these ideas are new.

## Positions, moves and transitions

| Question | Valanga interface | Your implementation supplies |
| --- | --- | --- |
| What position is this? | `State` | A hashable `tag`, `is_game_over()` and `pprint()` |
| Who acts next? | `HasTurn[RoleT]` | A `turn` property |
| Which moves can I try? | `Dynamics[StateT]` | `legal_actions(state)` |
| What happens after a move? | `Transition[StateT]` | The next state and optional end-of-game metadata |
| How do I display a move? | `Dynamics[StateT]` | `action_name` and `action_from_name` |

A **structural protocol** describes the methods and properties an object must
provide. Implementations need not inherit from it. Valanga supplies the protocol;
your game supplies the behavior.

`State.tag` identifies a state within the consuming application's scheme. A tag
is not automatically a serialized state. If restoration requires more
information, use a [checkpoint codec](checkpoints.md).

## Players and single-player puzzles

`Color.WHITE` and `Color.BLACK` describe the roles in a black/white game.
`SoloRole.SOLO`, also exported as `SOLO`, describes a single-player game.
Other hashable roles are possible; there is no need to invent opposing colors
for a puzzle.

`HasTurn[RoleT]` only requires `turn`. `TurnState[RoleT]` combines this capability
with the full `State` interface. Choose the narrowest interface your consumer
actually needs.

`PlayerProgressMessage` is a Color-specific progress helper. It is not part of
the generic role model.

## What happened, and why?

`OverEvent` separates three facts:

- `outcome`: win, loss, draw or unknown;
- `termination`: the game-defined reason play ended;
- `winner`: optional role metadata for a win.

A puzzle success can have `Outcome.WIN` without a winner. A chess win can name
`Color.WHITE`. A role-free failure uses `Outcome.LOSS`; `is_loss_for(role)` instead
asks whether that role lost to a **known other winner**.

Use explicit helpers such as `is_over()`, `is_draw()` and `is_success()`.
`Outcome.UNKNOWN` is not terminal according to `is_over()`. `OverEvent` rejects
truthiness checks, so test optional events with `event is not None`.

## A score is not a proof

`Value` contains a numeric `score`, a `Certainty` and optional result metadata or
a line of action keys. Its meaning comes from the producer and consumer's agreed
score convention.

| Certainty | What the label communicates |
| --- | --- |
| `ESTIMATE` | A prediction or heuristic judgment |
| `TERMINAL` | Evaluation of a finished position |
| `FORCED` | A result established by the producing algorithm |

The label does not prove a result or compute a score. Valanga stores the facts;
the game or search algorithm must justify them. Python `Value` is a data
container, not a finite-score validator. The independent Rust contract has its
own explicit construction checks; see the [native specification](../specs/game-core-v1.md).

## Reuse a representation

An evaluator may need a different view of a state: a feature vector, a compact
record or some other input. `ContentRepresentation` exposes
`get_evaluator_input(state)` without requiring a tensor library.

`RepresentationFactory` accepts two application-supplied callables: one builds
from a state, the other updates from a state, modifications and a previous
representation. `create_from_transition` uses the full-state path if either the
previous representation or modifications are absent; otherwise it uses the
incremental path. Your implementation defines what those modifications mean.

## Undo is optional

Some game engines avoid allocating a new state at every move. They can provide
`ReversibleDynamics[StateT, UndoT]`: `push(action)` returns an undo token, and
`pop(token)` restores the prior state. Keep the token paired with the engine and
operation that produced it. This optional protocol is separate from `Dynamics`;
immutable games need not implement it.

## Type checking and runtime behavior

Valanga 0.3.0 uses Python 3.14 native generic protocols. States and hashable keys
have explicit bounds. Key and role outputs are covariant; state inputs such as
selectors and representations are contravariant where appropriate.
`ContentRepresentation` defaults to `State` and `EvaluatorInput`.

Both mypy and Pyright check positive and intentionally invalid examples in the
repository. They verify interface relationships, including transition types and
undo tokens. They do not prove game rules, checkpoint payloads or mathematical
correctness.

For runtime annotation readers, use `typing.get_type_hints` for resolved types
and `annotationlib.get_annotations` with `Format.STRING` for annotation text.
See [contributing and validation](README.md) for the existing checks.

## Who owns what?

Valanga owns the shared contracts. Game implementations own legal moves, state
changes and persistence codecs. Search libraries own trees, exploration, value
propagation and search policy. Applications own training and scientific acceptance.
See the [ecosystem map](ecosystem.md) for independent projects that use these roles.
