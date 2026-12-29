(documentation-maintenance)=

# Contributing and documentation

The Sphinx source directory is the repository root, with configuration in
`docs/conf.py` and an explicit `include_patterns` list. This lets maintained
Markdown, the scientific glossary and existing guides keep their original paths
without copied prose. `index.rst` is the published landing page. Add a maintained
page to both the include list and navigation; keep dated reports in history.

The site uses Furo with neutral reading surfaces, blue accents and the supplied
Valanga light/dark wordmarks. The transparent standalone SVG is the favicon.
Assets in `docs/_static/brand/` are copied unchanged from the supplied brand kit.

The documentation-only tool pins are in `docs/requirements.txt`. In a separately
approved tools environment (reuse existing tools first):

```bash
python -m pip install -r docs/requirements.txt
python -m sphinx -W --keep-going -b html -c docs . docs/_build/html
```

Dependency setup is separate from build execution. The docs install does not
install the application, Torch, Qt, GPU runtimes or optional game backends.
API pages link real source definitions instead of mocking import failures or
importing the complete runtime. Runtime tests and installed-package acceptance
remain separate and required for runtime claims.

The dedicated docs workflow uses the same requirements and strict HTML command
as Read the Docs. No notebook execution, scientific launch or linkcheck crawl is
part of this small gate. Inspect local links and examples before review; use
existing consumer tests for behavior. Keep the final build commit and tool
versions with the HTML artifact. A local build with compatible older tools is
not exact pinned-tool hosted acceptance.

Read the Docs administration is separate from Git content: latest follows the
default branch, stable follows the highest eligible release tag, and PR previews
require configured project integration. Do not repair stale stable docs by
retagging a release. Apply configuration and trigger/review builds only with the
owner's authorization.

## Python development checks

Use an existing Python 3.14 environment with the pinned tools declared in
[project metadata](../pyproject.toml). Environment setup is separate from checking
source; Tox may install missing dependencies, so inspect its requirements before
running offline.

```bash
tox -e py314       # Runtime tests and coverage
tox -e lint        # Ruff and Pylint
tox -e typecheck   # Positive and negative mypy/Pyright contracts
tox -e build       # Wheel and source distribution
```

These are the existing Python CI lanes. For a focused runtime check in a prepared
environment:

```bash
python -m pytest --no-cov tests/test_over_event.py -q -x
```

Protocol changes should include a concrete producer and consumer, plus invalid
uses the type checkers must still reject. Both mypy and Pyright check key/role
covariance, selector/input contravariance, output covariance, state/transition
relationships and undo-token identity. See [advanced typing concepts](concepts.md#type-checking-and-runtime-behavior),
[agent guidance](../AGENTS.md), and the [native Rust guide](native_rust.md) for
the relevant companion checks.

## Documentation examples

`docs/examples/first_result.py` and `docs/examples/take_away.py` are complete
programs using the public Python API. The tutorials include them directly and
provide downloads; keep the expected output consistent with the executable files.
Short excerpts are marked `code-fragment` so they do not receive a misleading
copy button. Code remains selectable when JavaScript is unavailable.

Preserve existing inbound anchors when moving explanations. Keep historical
material, release tags and scientific evidence unchanged. A source build or
example run is not installed-package qualification.
