.. _valanga-documentation:

Valanga
=========

**A common language for games and the tools that play them.**

Valanga is a small Python library for describing game positions, moves and results.
Write your rules once; expose them through interfaces that search algorithms and
other tools can understand. There are no third-party runtime dependencies.

What changes when you make a move?
------------------------------------

Imagine a puzzle with three stones. You can take one or two at a time. The goal
is to clear the pile. Taking two stones leaves one:

.. raw:: html

   <figure class="transition-example" aria-label="Three stones, take two, one stone remains">
     <div class="transition-position">
       <span>Before</span><strong>3 stones</strong>
       <div class="stones" aria-hidden="true"><i></i><i></i><i></i></div>
     </div>
     <div class="transition-action"><span>Take 2</span><span class="transition-arrow" aria-hidden="true">→</span></div>
     <div class="transition-position">
       <span>After</span><strong>1 stone</strong>
       <div class="stones" aria-hidden="true"><i></i></div>
     </div>
     <figcaption>Your game decides what is legal and what happens next.</figcaption>
   </figure>

The position is a **state**. Taking two is an **action**. The resulting position
and any end-of-game information form a **transition**. Valanga gives these ideas
consistent Python interfaces. Your game supplies their behavior; a search library
can then ask for legal actions and try them without knowing your game's internals.

Start with a result
---------------------

A puzzle can be completed without a winning color. A two-player game can name
its winner. In :doc:`your first example <docs/getting_started>`, install Valanga
and describe both kinds of result in a few lines of Python.

Then write a small game
-------------------------

:doc:`Build the take-away puzzle <docs/your_game>` shown above. The complete,
downloadable program supplies positions, legal actions and transitions. Run it
first, then follow how each part fits the shared interface.

Understand the contracts
--------------------------

:doc:`Learn the concepts <docs/concepts>` when you need acting roles, estimates,
state representations or optional undo support. :doc:`Checkpoint contracts
<docs/checkpoints>` explain how a game can support saving and restoring states.

Find a signature
------------------

The :doc:`API reference <docs/api>` groups the public interfaces by what you want
to do and links their source definitions. There is also an independent,
:doc:`unpublished native Rust implementation <docs/native_rust>`.

``latest`` follows the development branch. Python examples use
APIs available in **Valanga 0.3.0**, which requires Python 3.14 or newer.
Use `release notes <https://github.com/victorgabillon/valanga/releases>`_ and the
selected documentation version when working with an installed package;
``stable`` and ``latest`` can describe different source revisions.

.. toctree::
   :maxdepth: 2
   :caption: Learn
   :hidden:

   docs/getting_started
   docs/your_game
   docs/concepts
   docs/checkpoints

.. toctree::
   :maxdepth: 1
   :caption: Reference
   :hidden:

   docs/api
   docs/ecosystem
   docs/native_rust
   specs/game-core-v1

.. toctree::
   :maxdepth: 1
   :caption: Contribute
   :hidden:

   docs/README
   docs/history
