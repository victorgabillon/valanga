# Build a small game

There are three stones in a pile. You can remove one or two per move.
Clear the pile to finish the puzzle. There is one player and no opponent.

We will write the rules in ordinary Python, then use Valanga's interfaces to
make those rules understandable to other tools. This tutorial does not run a
search algorithm: it plays the two moves `take 2`, then `take 1`.

## Run the complete game

After [installing Valanga](getting_started.md#install-and-run), download
{download}`take_away.py <examples/take_away.py>` and run:

```bash
python take_away.py
```

Expected output:

```text
Stones remaining: 3
Legal actions: [1, 2]
take 2 -> Stones remaining: 1
Legal actions: [1]
take 1 -> Stones remaining: 0
Puzzle complete: True
```

The program is self-contained and uses the public **Valanga 0.3.0** API.
The code excerpts below are explained pieces of that program; use the download
or the complete source at the end when you want to run it.

## 1. Describe the position

Only the number of stones changes. An immutable `Position` stores that number,
returns a stable `tag`, reports whether play is over, and provides readable text.
It also carries the single-player role `SOLO`.

```{literalinclude} examples/take_away.py
:language: python
:start-at: @dataclass(frozen=True)
:end-at: return f"Stones remaining: {self.remaining}"
:class: code-fragment
```

These methods satisfy `State`. Adding `turn` also satisfies
`TurnState[SoloRole]`. The class does not inherit from either protocol:
**its methods and properties are what matter**.

For this puzzle, a stone count uniquely describes a position. In a two-player
game, the same count with a different player to move may be a different state;
its tag must preserve the information your consumer needs to distinguish.

## 2. Offer the legal moves

With three stones, the choices are `1` and `2`; with one stone, only `1` is legal.
With no stones, there are no legal actions. `TakeAway.legal_actions` calculates
those keys from the position.

Valanga's `Dynamics` protocol expects a resettable action iterator, rather than
a plain list. The example's small `Actions` class provides iteration,
`get_all()`, the eagerly generated keys, and `copy_with_reset()`. That lets a
consumer inspect choices without sharing another consumer's iteration cursor.

This example stores all available keys eagerly because there are at most two.
The same interface also permits game implementations that generate moves lazily.

## 3. Apply a move

`step` checks that the move is legal, creates the next immutable position and
returns a `Transition`. Reaching zero attaches a successful `OverEvent`.

```{literalinclude} examples/take_away.py
:language: python
:start-at:     def step(
:end-before:     def action_name(
:dedent: 4
:class: code-fragment
```

A `Transition` carries the next state and optional metadata. It does not enforce
your game's rules. Here, `step` refuses negative moves, oversized moves, unknown
keys and moves after completion. The original `Position` remains unchanged.

The optional `modifications` field is useful when an application can update a
representation from a state difference. This puzzle needs no difference record.

## 4. Use the shared interface

The example's `main` function declares `game: Dynamics[Position]`, then asks
for legal actions and calls `step`. It does not inspect the rule implementation.
`action_name` and `action_from_name` translate between keys and readable names.

This is the benefit of a shared contract: another game can provide the same
operations while keeping its own state representation and rules. A type checker
can check that the methods fit; tests still need to check that the rules are right.

## Complete source

This includes the action iterator and both name-conversion methods. Copy the whole
program, or use the download above:

```{literalinclude} examples/take_away.py
:language: python
```

## Where to go next

Read [concepts](concepts.md) for two-player roles, score certainty and optional
representations. [Atomheart](https://atomheart.readthedocs.io/en/latest/) supplies
ready-made game implementations; [Anemone](https://algorhino-anemone.readthedocs.io/en/latest/)
can search compatible games. Valanga itself remains independent of both.
