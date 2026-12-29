<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/victorgabillon/valanga/main/docs/_static/brand/Valanga-horizontal.svg">
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/victorgabillon/valanga/main/docs/_static/brand/Valanga-dark.svg">
  <img src="https://raw.githubusercontent.com/victorgabillon/valanga/main/docs/_static/brand/Valanga-horizontal.png" alt="Valanga — shared game interfaces" width="480">
</picture>

# Valanga

**A common language for games and the tools that play them.**

Valanga is a small Python library for describing game positions, moves and results.
Write your rules once; expose them through interfaces that search algorithms and
other tools can understand. It has no third-party runtime dependencies.

[First example](#quick-start) ·
[Documentation: latest](https://valanga.readthedocs.io/en/latest/) ·
[Stable](https://valanga.readthedocs.io/en/stable/) ·
[Build a game](https://valanga.readthedocs.io/en/latest/docs/your_game.html) ·
[API reference](https://valanga.readthedocs.io/en/latest/docs/api.html)

[![PyPI](https://img.shields.io/pypi/v/valanga)](https://pypi.org/project/valanga/)
[![CI](https://github.com/victorgabillon/valanga/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/victorgabillon/valanga/actions/workflows/ci.yaml?query=branch%3Amain)
[![Documentation: latest](https://img.shields.io/badge/docs-latest-blue)](https://valanga.readthedocs.io/en/latest/)
[![Python compatibility](https://img.shields.io/badge/Python-3.14%2B-blue)](https://pypi.org/project/valanga/)

## Why use it?

A game engine knows its rules. A search algorithm wants to ask which moves are
legal and what happens next. Valanga defines their shared interfaces so neither
needs to depend on the other's implementation.

It also keeps different kinds of games distinct. A chess result can name a winning
color; a single-player puzzle can report success without inventing an opponent.
You can use Valanga with your own tools, independently of the rest of the ecosystem.

## Installation

Requires **Python 3.14+**. Install and import `valanga`:

```bash
python -m pip install valanga==0.3.0
```

The examples below use the released **0.3.0** API. Documentation **latest** follows
the development branch; **stable** follows a release snapshot. Select the version
that matches your package and consult the
[release notes](https://github.com/victorgabillon/valanga/releases) before upgrading.

## Quick start

A puzzle reaches its goal. Record that result without naming a winning player:

```python
from enum import Enum, auto

from valanga import Outcome, OverEvent


class Termination(Enum):
    GOAL_REACHED = auto()


result = OverEvent(outcome=Outcome.WIN, termination=Termination.GOAL_REACHED)
print("Goal reached:", result.is_success())
print("Winner needed:", result.winner is not None)
```

```text
Goal reached: True
Winner needed: False
```

For a two-player win, supply `winner=Color.WHITE` or `winner=Color.BLACK`.
The [first-result tutorial](https://valanga.readthedocs.io/en/latest/docs/getting_started.html)
includes a complete example of both cases. Game rules decide when play ends;
Valanga gives the result a common form.

## Sharing a protocol

A protocol describes what an object provides. Implementations need not inherit
from it. This complete program describes a position with three stones remaining:

```python
from dataclasses import dataclass

from valanga import State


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


print(describe(Position(3)))  # 3 remaining
```

A full game adds legal actions and `step` through `Dynamics`.
[Build the take-away puzzle](https://valanga.readthedocs.io/en/latest/docs/your_game.html)
to run a complete example with positions, legal moves, transitions and terminal
results. Type checking can verify interface compatibility; tests still need to
verify the game rules.

## Key concepts

| You want to describe… | Use… |
| --- | --- |
| A position | `State` |
| Who acts next | `HasTurn[RoleT]` or `TurnState[RoleT]` |
| Legal moves and their results | `Dynamics[StateT]` and `Transition[StateT]` |
| Why a game ended and who won | `Outcome` and `OverEvent[RoleT]` |
| A score and how certain it is | `Value` and `Certainty` from `valanga.evaluations` |
| Input for an evaluator | `ContentRepresentation` and `RepresentationFactory` |
| Optional undo support | `ReversibleDynamics[StateT, UndoT]` |
| Saving and restoring a state | The checkpoint codec protocols |

Read [concepts](https://valanga.readthedocs.io/en/latest/docs/concepts.html) for
roles, certainty and ownership, or the
[API reference](https://valanga.readthedocs.io/en/latest/docs/api.html) for signatures.
`PlayerProgressMessage` remains a Color-specific helper, separate from generic roles.

Game implementations supply rules and persistence codecs; search libraries own
trees and search policies. Valanga depends on neither game engines nor search or
tensor libraries.

## Related projects and releases

[Atomheart](https://atomheart.readthedocs.io/en/latest/) implements games using
these contracts; [Anemone](https://algorhino-anemone.readthedocs.io/en/latest/)
consumes them for search. [Coral](https://algorhino-coral.readthedocs.io/en/latest/)
provides neural evaluators. Each library has its own release identity.

Use [development documentation](https://valanga.readthedocs.io/en/latest/),
[release notes](https://github.com/victorgabillon/valanga/releases) or the
[versioned 0.3.0 source](https://github.com/victorgabillon/valanga/tree/v0.3.0)
as appropriate. A documentation update does not release a new package.

## Independent native Rust

The `rust/` crate is an unpublished native 0.1.0 implementation requiring Rust
1.99+, independent of Python and neural libraries. Python packaging is unchanged.
See [native Rust setup and supported scope](https://valanga.readthedocs.io/en/latest/docs/native_rust.html)
for build instructions, focused checks and the shared behavioral specification.

## Development

The [contributor and documentation guide](https://github.com/victorgabillon/valanga/blob/main/docs/README.md)
covers pinned checks and local preview builds.
[Agent guidance](https://github.com/victorgabillon/valanga/blob/main/AGENTS.md)
explains how to review protocol changes. Show a concrete supported caller and an
incorrect use that type checkers must still reject.

The [advanced concepts](https://valanga.readthedocs.io/en/latest/docs/concepts.html#type-checking-and-runtime-behavior)
cover Python 3.14 deferred annotations, variance, bounds and representation defaults.

## License

[GPL-3.0-only](https://github.com/victorgabillon/valanga/blob/main/LICENSE).
