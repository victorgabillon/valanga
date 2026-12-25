# Installation and quickstart

The Python requirement and runtime dependencies are declared in
[project metadata](../pyproject.toml). Examples target Python 3.14; a higher version is not automatically qualified.
Select a released version deliberately; a development checkout can differ from PyPI.

```bash
python -m pip install valanga
```

This command is installation guidance, not part of building these docs.
Inspect resolved dependencies and reuse an existing compatible environment where
possible. Preserve frozen scientific environments and record actual package origins.

A small public-API example:

```python
from enum import Enum, auto
from valanga import Outcome, OverEvent


class Termination(Enum):
    GOAL = auto()


result = OverEvent(outcome=Outcome.WIN, termination=Termination.GOAL)
assert result.is_success()
```
