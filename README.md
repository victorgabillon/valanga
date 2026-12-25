# valanga

[Documentation](index.rst) · [Build and contribute](docs/README.md)

![Python 3.14](https://img.shields.io/badge/python-3.14-blue?logo=python)
[![Tests](https://github.com/victorgabillon/valanga/actions/workflows/ci.yaml/badge.svg?label=tests)](https://github.com/victorgabillon/valanga/actions/workflows/ci.yaml)
[![License: GPL v3](https://img.shields.io/github/license/victorgabillon/valanga)](LICENSE)

Shared Python types and lightweight utilities for describing turn-based games and their evaluations. The package exposes protocols for representing states, outcomes, and state representations that other libraries can build on.

## Release 0.3.0

This release requires Python 3.14 and includes native generic protocols with
explicit state and hashable-key bounds, precise representation defaults, and
deferred annotations. Both mypy and Pyright validate the generic contracts;
game primitives and evaluation behavior are preserved.

## Key concepts
- **Game primitives**: `State`, `HasTurn[RoleT]`, and `TurnState[RoleT]` model states and acting roles. `Color` remains the natural role type for black/white games, while `SoloRole` supports single-player sequential games without fake color semantics. See [game primitives](src/valanga/game.py).
- **Evaluations**: `Value` carries a score, certainty level, and optional terminal `OverEvent` metadata. See [evaluations](src/valanga/evaluations.py).
- **Game termination**: `OverEvent` stores `outcome`, `termination`, and optional `winner` metadata. See [terminal events](src/valanga/over_event.py).
- **State representations**: `ContentRepresentation` defines how to turn a `State` into evaluator input, and `RepresentationFactory` builds or updates those representations from states and modifications. See [representations](src/valanga/represention_for_evaluation.py) and [their factory](src/valanga/representation_factory.py).
- **Progress reporting**: `PlayerProgressMessage` is a Color-specific helper for per-player progress reporting. It is not part of the core generic role model. See [progress messages](src/valanga/progress_messsage.py).

Game implementations supply the rules and persistence codecs; search libraries
own tree storage and search policies. Valanga defines their shared contracts,
without depending on engines, search implementations or tensor libraries.

## Installation
```bash
pip install valanga==0.3.0
```
The project targets Python 3.14 and has no required runtime dependencies.

## Quick start
Below is a minimal example that records both a two-player terminal result and a single-player terminal result:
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

To wire in a custom state representation, supply callables to `RepresentationFactory` that know how to build representations from a `State` and its modifications.

## Development

See [contributor guidance](AGENTS.md) for protocol changes. A minimal review
should show how the change affects a concrete caller and which incorrect uses
the type checkers must still reject.

Use a Python 3.14 development environment with the pinned tools declared in
[pyproject.toml](pyproject.toml). Reuse an existing compatible environment where
available; environment setup is separate from validation. Tox may install missing
dependencies, so inspect its requirements before running it offline.

```bash
tox -e py314       # Runtime tests and coverage
tox -e lint        # Ruff and Pylint
tox -e typecheck   # Positive and negative mypy/Pyright contracts
tox -e build       # Wheel and source distribution
```

`tox` runs all four environments, as does [CI](.github/workflows/ci.yaml).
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