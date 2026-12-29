(installation-and-quickstart)=

# Your first result

A puzzle is finished when you reach its goal. A chess game may finish with a
winner. Both cases need a way to say **what happened**, without pretending that every
game has two players.

This first example records a successful puzzle result. You only need Python
**3.14 or newer**; Valanga has no third-party runtime dependencies.

## Install and run

Install the released package in your Python environment:

```bash
python -m pip install valanga==0.3.0
```

Download {download}`first_result.py <examples/first_result.py>` and run it from
the directory where you saved it:

```bash
python first_result.py
```

You should see:

```text
Goal reached: True
Winner needed: False
```

Here is the entire program, ready to copy into `first_result.py`:

```{literalinclude} examples/first_result.py
:language: python
```

`Outcome.WIN` means success here. `Termination.GOAL_REACHED` explains why the
puzzle ended; you define the reasons that make sense for your game.
There is no winner to name in this single-player example.

## Describe a two-player win

For a game with White and Black, supply the winning color. This is another
complete program:

```python
from enum import Enum, auto

from valanga import Color, Outcome, OverEvent


class Termination(Enum):
    CHECKMATE = auto()


result = OverEvent(
    outcome=Outcome.WIN,
    termination=Termination.CHECKMATE,
    winner=Color.WHITE,
)
print("White won:", result.is_win_for(Color.WHITE))
print("Black lost:", result.is_loss_for(Color.BLACK))
```

Both lines print `True`. The result records a checkmate; it does not calculate
whether a position is checkmate. The game implementation makes that decision.

An `OverEvent` deliberately has no truth value. Ask `result.is_success()` or
`result.is_over()`; if an event is optional, test `result is not None`.
Do not write `if result:`.

## What comes next?

You can now express a game result. [Build the take-away puzzle](your_game.md)
to describe positions, legal moves and the result of applying each move.

For installation details, see [package metadata](../pyproject.toml) and
[release notes](https://github.com/victorgabillon/valanga/releases).
This guide uses the published 0.3.0 interfaces. `latest` follows development;
`stable` follows a release snapshot. Select the version that matches your package.
