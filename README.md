# Valanga

Valanga defines shared Python interfaces for turn-based games: positions, legal
actions, transitions and evaluation results. A game engine and a search library
can agree on those interfaces without depending on each other's implementation.
It has no third-party runtime dependencies.

For example, chess and a single-player puzzle can both report a terminal result,
while only chess needs a winning color. Valanga preserves that distinction instead
of making a puzzle pretend to have black and white players.

[Quick start](#quick-start) ·
[Development documentation](https://valanga.readthedocs.io/en/latest/) ·
[PyPI](https://pypi.org/project/valanga/) ·
[Build and contribute](https://github.com/victorgabillon/valanga/blob/main/docs/README.md)

[![PyPI](https://img.shields.io/pypi/v/valanga)](https://pypi.org/project/valanga/)
[![CI](https://github.com/victorgabillon/valanga/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/victorgabillon/valanga/actions/workflows/ci.yaml?query=branch%3Amain)
[![Documentation: latest](https://img.shields.io/badge/docs-latest-blue)](https://valanga.readthedocs.io/en/latest/)
[![Python compatibility](https://img.shields.io/badge/Python-3.14%2B-blue)](https://pypi.org/project/valanga/)

## Installation

Requires **Python 3.14+**. Install and import `valanga`.

```bash
python -m pip install valanga
```

## Quick start

Record a two-player terminal result and a single-player terminal result:

```python
from enum import Enum, auto

from valanga import Color, Outcome, OverEvent


class ChessTermination(Enum):
    CHECKMATE = auto()


class PuzzleTermination(Enum):
    GOAL_REACHED = auto()


# Two-player result: white wins by checkmate.
checkmate = OverEvent(
    outcome=Outcome.WIN,
    termination=ChessTermination.CHECKMATE,
    winner=Color.WHITE,
)

# Single-player result: the puzzle objective was reached.
puzzle_clear = OverEvent(
    outcome=Outcome.WIN,
    termination=PuzzleTermination.GOAL_REACHED,
)

print(checkmate.is_win_for(Color.WHITE))  # -> True
print(puzzle_clear.is_success())  # -> True
```

## Sharing a protocol

A structural protocol describes what an object provides; implementations do not
need to inherit from it. Here is a complete, small `State` example:

```python
from dataclasses import dataclass

from valanga.game import State


@dataclass(frozen=True)
class Position:
    remaining: int

    @property
    def tag(self) -> int:
        return self.remaining

    def is_game_over(self) -> bool:
        return self.remaining == 0

    def pprint(self) -> str:
        return f"{self.remaining} remaining"


def describe(state: State) -> str:
    return state.pprint()


assert describe(Position(3)) == "3 remaining"
```

This describes a state, not the rules of a complete game. A game implementation
supplies legal actions and `step` through `Dynamics`; a search library consumes
them. Type checking can verify interface compatibility, but cannot prove that
the game rules or checkpoint contents are correct.

To build a custom state representation, supply `RepresentationFactory` with
callables that understand your `State` and its modifications.

## Key concepts
- **Game primitives**: `State`, `HasTurn[RoleT]`, and `TurnState[RoleT]` model states and acting roles. `Color` remains the natural role type for black/white games, while `SoloRole` supports single-player sequential games without fake color semantics. See [game primitives](https://github.com/victorgabillon/valanga/blob/main/src/valanga/game.py).
- **Evaluations**: `Value` carries a score, certainty level, and optional terminal `OverEvent` metadata. See [evaluations](https://github.com/victorgabillon/valanga/blob/main/src/valanga/evaluations.py).
- **Game termination**: `OverEvent` stores `outcome`, `termination`, and optional `winner` metadata. See [terminal events](https://github.com/victorgabillon/valanga/blob/main/src/valanga/over_event.py).
- **State representations**: `ContentRepresentation` defines how to turn a `State` into evaluator input, and `RepresentationFactory` builds or updates those representations from states and modifications. See [representations](https://github.com/victorgabillon/valanga/blob/main/src/valanga/represention_for_evaluation.py) and [their factory](https://github.com/victorgabillon/valanga/blob/main/src/valanga/representation_factory.py).
- **Progress reporting**: `PlayerProgressMessage` is a Color-specific helper for per-player progress reporting. It is not part of the core generic role model. See [progress messages](https://github.com/victorgabillon/valanga/blob/main/src/valanga/progress_messsage.py).

Game implementations supply the rules and persistence codecs; search libraries
own tree storage and search policies. Valanga defines their shared contracts,
without depending on engines, search implementations or tensor libraries.

## Development

See [agent guidance](https://github.com/victorgabillon/valanga/blob/main/AGENTS.md) for protocol changes. A minimal review
should show how the change affects a concrete caller and which incorrect uses
the type checkers must still reject.

Use a Python 3.14 development environment with the pinned tools declared in
[pyproject.toml](https://github.com/victorgabillon/valanga/blob/main/pyproject.toml). Reuse an existing compatible environment where
available; environment setup is separate from validation. Tox may install missing
dependencies, so inspect its requirements before running it offline.

```bash
tox -e py314       # Runtime tests and coverage
tox -e lint        # Ruff and Pylint
tox -e typecheck   # Positive and negative mypy/Pyright contracts
tox -e build       # Wheel and source distribution
```

`tox` runs all four environments, as does [CI](https://github.com/victorgabillon/valanga/blob/main/.github/workflows/ci.yaml).
For a focused runtime check in an already prepared environment, use
`python -m pytest --no-cov tests/test_over_event.py -q` from the repository root.
The runnable quick-start example uses the same public imports as these tests.

Python 3.14 uses deferred annotations by default. Runtime consumers should use
`typing.get_type_hints` for resolved types and `annotationlib.get_annotations`
with `Format.STRING` when annotation text is needed. Generic protocols use native
type parameters; acting roles and branch keys retain their hashable bounds.

Generic type contracts are checked by both mypy and Pyright in `tox -e typecheck`.
The fixtures verify key/role covariance, selector/input contravariance, output
covariance, state/transition relationships and undo-token identity. Both checkers
must also reject the marked invalid examples in `tests/typing/invalid.py`.
`Dynamics` and `ReversibleDynamics` require a `State`; tag resolvers require
hashable tags. `ContentRepresentation` defaults to `State` and `EvaluatorInput`.
These bounds and defaults are declared on the native type parameters themselves.
## Related projects and releases

[Atomheart](https://github.com/victorgabillon/atomheart) implements games using
these contracts; [Anemone](https://github.com/victorgabillon/anemone) consumes them
for search. Valanga can also be used independently of either library.
See [GitHub Releases](https://github.com/victorgabillon/valanga/releases) for
versioned compatibility notes, including the Python 3.14 generic contracts.

Licensed under [GPL-3.0](https://github.com/victorgabillon/valanga/blob/main/LICENSE).

## Independent native Rust

The `rust/` crate is an unpublished native 0.1.0 implementation requiring Rust
1.99+, independent of Python and neural libraries. Python packaging is unchanged.
See [native Rust setup and supported scope](docs/native_rust.md) for sibling-checkout
build instructions, focused checks and the shared behavioral specification.
