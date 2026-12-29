"""Describe a successful puzzle result with Valanga."""

from enum import Enum, auto

from valanga import Outcome, OverEvent


class Termination(Enum):
    """Reasons this example puzzle can end."""

    GOAL_REACHED = auto()


result = OverEvent(outcome=Outcome.WIN, termination=Termination.GOAL_REACHED)
print("Goal reached:", result.is_success())
print("Winner needed:", result.winner is not None)
