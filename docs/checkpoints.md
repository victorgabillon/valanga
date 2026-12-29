# Saving and restoring a state

A search may need to stop now and continue later. Saving an identifier is enough
only if the game can reconstruct the complete position from it. Some games need
a fuller record.

Valanga defines optional interfaces for that reconstruction. It does not write
checkpoint files, schedule saves or decide whether a saved search is safe to resume.

## Start with a whole-state codec

`StateCheckpointCodec[StateT]` asks a game implementation for two operations:

| Operation | Purpose |
| --- | --- |
| `dump_state_ref(state)` | Produce a domain-specific payload for a state |
| `load_state_ref(payload)` | Reconstruct the corresponding state |

The payload can be a reversible tag or structured data. The implementation owns
its format and validation. `State.tag` alone does not promise reconstructability.

If a domain truly can reconstruct from a hashable tag, the narrower
`StateFromTagResolver[StateT, TagT]` provides `state_from_tag(tag)`.

## Add cheap summaries when useful

`StateCheckpointSummaryCodec` can return a `CheckpointStateSummary` while the
state is already available. Its optional `tag` and `is_terminal` fields let a
consumer inspect basic facts without restoring the whole state.

An unavailable field is `None`, not an invented value. A summary is metadata;
it does not replace the state payload.

## Use anchors and differences for larger states

`IncrementalStateCheckpointCodec[StateT, AnchorRefT, DeltaRefT, BranchRefT]`
separates self-contained anchors from differences relative to a parent:

- `dump_anchor_ref` and `load_anchor_ref` save and restore an anchor;
- `dump_delta_from_parent` describes a child relative to its concrete parent,
  with optional branch context;
- `load_child_from_delta` reconstructs a child using that parent and difference.

The game owns reconstruction. The higher-level consumer decides when to use
anchors, how to store references and how to verify the complete checkpoint's
provenance and consistency. Supporting this protocol does not by itself establish
recovery correctness or compatibility with a historical checkpoint.

See the {ref}`public API <checkpoint-interfaces>` for exact definitions and
[historical material](history.md) for the distinction between current interfaces
and retained scientific evidence.
