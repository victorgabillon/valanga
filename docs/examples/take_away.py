"""A complete single-player take-away puzzle using Valanga's public contracts."""

from dataclasses import dataclass, field
from enum import Enum, auto
from typing import Self

from valanga import (
    SOLO,
    BranchKey,
    Dynamics,
    Outcome,
    OverEvent,
    Role,
    SoloRole,
    Transition,
)


class Termination(Enum):
    """Name the reason this puzzle ends."""

    CLEARED = auto()


@dataclass(frozen=True)
class Position:
    """The number of stones still to remove."""

    remaining: int
    turn: SoloRole = SOLO

    def __post_init__(self) -> None:
        """Reject an impossible position."""
        if self.remaining < 0:
            message = "The number of stones cannot be negative."
            raise ValueError(message)

    @property
    def tag(self) -> int:
        """Identify this position within the take-away puzzle."""
        return self.remaining

    def is_game_over(self) -> bool:
        """Finish when no stones remain."""
        return self.remaining == 0

    def pprint(self) -> str:
        """Describe the remaining stones."""
        return f"Stones remaining: {self.remaining}"


@dataclass
class Actions:
    """A resettable iterator over this position's legal action keys."""

    keys: tuple[int, ...]
    sort_branch_keys: bool = False
    _cursor: int = field(default=0, init=False)

    @property
    def all_generated_keys(self) -> tuple[int, ...]:
        """Return all keys, which this small iterator generates eagerly."""
        return self.keys

    def __iter__(self) -> Self:
        """Continue iteration from the current cursor."""
        return self

    def __next__(self) -> int:
        """Yield the next key, or finish iteration."""
        if self._cursor == len(self.keys):
            raise StopIteration
        key = self.keys[self._cursor]
        self._cursor += 1
        return key

    def more_than_one(self) -> bool:
        """Report whether the position offers a choice."""
        return len(self.keys) > 1

    def get_all(self) -> tuple[int, ...]:
        """Return every legal key without advancing the iterator."""
        return self.keys

    def copy_with_reset(self) -> Self:
        """Return an independent iterator starting at the first key."""
        return type(self)(self.keys)


class TakeAway:
    """Remove one or two stones; clearing the pile completes the puzzle."""

    def legal_actions(self, state: Position) -> Actions:
        """Offer only moves that leave a nonnegative pile."""
        return Actions(tuple(range(1, min(2, state.remaining) + 1)))

    def _checked_action(self, state: Position, action: BranchKey) -> int:
        """Reject actions outside the current legal choices."""
        if (
            not isinstance(action, int)
            or isinstance(action, bool)
            or action not in self.legal_actions(state).get_all()
        ):
            message = "Choose one of this position's legal actions."
            raise ValueError(message)
        return action

    def step(self, state: Position, action: BranchKey) -> Transition[Position]:
        """Apply a legal action without modifying the original state."""
        amount = self._checked_action(state, action)
        next_state = Position(state.remaining - amount)
        event: OverEvent[Role] | None = None
        if next_state.is_game_over():
            event = OverEvent(outcome=Outcome.WIN, termination=Termination.CLEARED)
        return Transition(
            next_state=next_state,
            is_over=next_state.is_game_over(),
            over_event=event,
        )

    def action_name(self, state: Position, action: BranchKey) -> str:
        """Turn an action key into a readable name."""
        return f"take {self._checked_action(state, action)}"

    def action_from_name(self, state: Position, name: str) -> BranchKey:
        """Resolve one of this position's readable action names."""
        for action in self.legal_actions(state):
            if self.action_name(state, action) == name:
                return action
        message = "The action name does not match a legal move."
        raise ValueError(message)


def main() -> None:
    """Run a complete puzzle through the shared Dynamics interface."""
    game: Dynamics[Position] = TakeAway()
    position = Position(3)
    print(position.pprint())
    for name in ("take 2", "take 1"):
        print("Legal actions:", list(game.legal_actions(position)))
        action = game.action_from_name(position, name)
        transition = game.step(position, action)
        position = transition.next_state
        print(f"{name} -> {position.pprint()}")
        if transition.over_event is not None:
            print("Puzzle complete:", transition.over_event.is_success())


if __name__ == "__main__":
    main()
