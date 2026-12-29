# Native game contracts v1

Valanga owns this vocabulary, not game rules or search algorithms. The maintained
Python interfaces remain in `src/valanga/game.py`, `dynamics.py` and `evaluations.py`;
the independent native surface is `rust/src/lib.rs`. Rust 0.1 is an explicitly
smaller capability set than Python 0.3.0.

`Game` associates a state, action, exact identity key, player, outcome and error.
It supplies ordered legal actions, immutable transitions and authoritative status.
An active state has at least one action; a terminal state has none and carries a
typed outcome. A successor must not mutate its input. Equal keys within one game
instance mean equal rule-relevant state, including history when rules depend on it.
Hash collisions must still be resolved by key equality. Enumeration replaces the
output buffer, is duplicate-free, and has reproducible order. Action `Ord` supplies
the final tie break; string-action compatibility uses lexical ordering.

Native states/actions do not require `Clone`, `Send`, serialization, Python types
or tensor types. The first producer is Atomheart integer reduction; the first
consumer is Anemone single-agent max. Native Nim and Anemone minimax now use typed
players and outcomes. `Status<Player, Outcome>` does not itself promise arbitrary
multiplayer search support. Transition deltas, reversible cursors and feature
representations remain unsupported until a concrete native consumer justifies
their contracts. Settled recovery uses the separate optional codec below.

`Score` is finite binary64 and normalizes signed zero. `Value` distinguishes
estimate, terminal and forced certainty. Max comparison orders score first and
exactness second; terminal and forced values tie on exactness. This is separate
from an outcome: the terminal game state owns the outcome, and search owns the
proof path. Python's `Value` dataclass alone does not enforce finite scores;
native prediction boundaries do. This stronger boundary is explicit, not a claim
of constructor API identity.

## Maintenance map

| Change | Python consideration | Rust consideration | Evidence |
|---|---|---|---|
| Game contract | `game.py`, `dynamics.py`, positive/negative typing tests | `rust/src/lib.rs` and both consuming crates | Atomheart owned rule fixtures; Anemone owned graph fixtures |
| Scalar/certainty meaning | `evaluations.py`; Anemone semantic comparator | `Score`, `Value::compare_max` | Native finite/tie test; Anemone backup conformance |
| New capability | Named producer and consumer first | Separate opt-in trait only when needed | Supported/rejected calls; behavioral fixture in owning repository |

The compile-fail doctest rejects a non-game; Atomheart and Anemone's non-Clone test
states are positive native consumers. Existing Python structural contracts are
unchanged. Keep one specification here and link it from consumers; do not copy it.

## Optional native recovery codec

`StateCodec` is separate from `Game`. Atomheart's Integer, Nim and Morpion games supply its
canonical state, exact-key and action encodings; Anemone snapshot/restore consumes
them. A stable codec ID identifies the rules, identity meaning and action order.
Changes to any of those meanings require a new ID. Decoders reject malformed
input. Game implementers who do not need recovery have no new required methods.
Search topology, values, evidence and evaluator profiles remain Anemone's concern.

The authoritative maintained support inventory is [capabilities.json](capabilities.json).
See [contributor guidance](../CONTRIBUTING.md) for paired checks and source/dependency
evidence boundaries.
